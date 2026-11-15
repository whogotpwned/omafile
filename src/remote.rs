//! SSH hosts, GTK bookmarks and mounting remote locations (SFTP via GVFS).

use gtk::{gio, glib};
use gtk::prelude::*;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct SshHost {
    pub alias: String,
    pub hostname: String,
    pub user: Option<String>,
    pub port: Option<u16>,
}

impl SshHost {
    pub fn uri(&self) -> String {
        let mut uri = String::from("sftp://");
        if let Some(user) = &self.user {
            uri.push_str(user);
            uri.push('@');
        }
        uri.push_str(&self.hostname);
        if let Some(port) = self.port {
            uri.push_str(&format!(":{port}"));
        }
        uri.push('/');
        uri
    }
}

/// Hosts from `~/.ssh/config` and the files it includes, ignoring wildcard patterns.
pub fn ssh_hosts() -> Vec<SshHost> {
    let path = glib::home_dir().join(".ssh/config");
    parse_ssh_config(&read_with_includes(&path, &path.parent().map(|p| p.to_path_buf()).unwrap_or_default(), 0))
}

/// The text of an ssh config with every `Include` put in its place (the way ssh reads it:
/// paths relative to `~/.ssh`, `~` expanded, `*` in the file name). Tools that manage keys
/// and tunnels (Bitwarden, 1Password, cloudflared) often put their hosts in such a file.
pub fn read_with_includes(path: &std::path::Path, ssh_dir: &std::path::Path, depth: u8) -> String {
    let Ok(text) = std::fs::read_to_string(path) else { return String::new() };
    if depth > 4 {
        return text;
    }
    let mut out = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let include = trimmed.split_once(char::is_whitespace).filter(|(key, _)| key.eq_ignore_ascii_case("include")).map(|(_, rest)| rest.trim());
        match include {
            Some(patterns) => {
                for pattern in patterns.split_whitespace() {
                    for file in included_files(pattern, ssh_dir) {
                        out.push_str(&read_with_includes(&file, ssh_dir, depth + 1));
                        out.push('\n');
                    }
                }
            }
            None => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The files an `Include` pattern names, in name order.
pub fn included_files(pattern: &str, ssh_dir: &std::path::Path) -> Vec<PathBuf> {
    let expanded = match pattern.strip_prefix("~/") {
        Some(rest) => glib::home_dir().join(rest),
        None if pattern.starts_with('/') => PathBuf::from(pattern),
        None => ssh_dir.join(pattern),
    };
    let Some(name) = expanded.file_name().map(|n| n.to_string_lossy().to_string()) else { return Vec::new() };
    if !name.contains('*') {
        return if expanded.is_file() { vec![expanded] } else { Vec::new() };
    }
    let Some(dir) = expanded.parent() else { return Vec::new() };
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.is_file() && p.file_name().is_some_and(|n| crate::backup::glob(&name, &n.to_string_lossy()))).collect()).unwrap_or_default();
    files.sort();
    files
}

/// The socket of an SSH agent that holds keys, when the environment names none that
/// works: Bitwarden's, 1Password's, the system's. `chosen` is what Preferences says.
pub fn ssh_agent_socket(chosen: Option<&str>) -> Option<PathBuf> {
    let is_socket = |p: &std::path::Path| std::fs::metadata(p).map(|m| std::os::unix::fs::FileTypeExt::is_socket(&m.file_type())).unwrap_or(false);
    if let Some(path) = chosen.map(str::trim).filter(|s| !s.is_empty()).map(|s| PathBuf::from(s.replace("~/", &format!("{}/", glib::home_dir().display())))) {
        return is_socket(&path).then_some(path);
    }
    if let Some(current) = std::env::var_os("SSH_AUTH_SOCK").map(PathBuf::from).filter(|p| is_socket(p)) {
        return Some(current);
    }
    let home = glib::home_dir();
    let runtime = glib::user_runtime_dir();
    let candidates = [
        home.join(".bitwarden-ssh-agent.sock"),
        home.join(".var/app/com.bitwarden.desktop/data/.bitwarden-ssh-agent.sock"),
        home.join("snap/bitwarden/current/.bitwarden-ssh-agent.sock"),
        home.join(".1password/agent.sock"),
        runtime.join("ssh-agent.socket"),
        runtime.join("gcr/ssh"),
        runtime.join("keyring/ssh"),
        runtime.join("gnupg/S.gpg-agent.ssh"),
    ];
    candidates.into_iter().find(|p| is_socket(p))
}

/// Make the agent known to this process and to the services the desktop starts for it
/// (GVFS's sftp backend, through D-Bus activation), so that keys held by Bitwarden or
/// 1Password unlock servers here as they do in a terminal.
pub fn arm_ssh_agent(chosen: Option<&str>) -> Option<PathBuf> {
    let socket = ssh_agent_socket(chosen)?;
    let value = socket.to_string_lossy().to_string();
    if std::env::var("SSH_AUTH_SOCK").ok().as_deref() != Some(value.as_str()) {
        std::env::set_var("SSH_AUTH_SOCK", &value);
    }
    let _ = std::process::Command::new("dbus-update-activation-environment").arg("--systemd").arg(format!("SSH_AUTH_SOCK={value}")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Some(socket)
}

pub fn parse_ssh_config(text: &str) -> Vec<SshHost> {
    let mut hosts: Vec<SshHost> = Vec::new();
    let mut current: Option<SshHost> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = match line.split_once([' ', '=', '\t']) {
            Some((k, v)) => (k.trim().to_ascii_lowercase(), v.trim().trim_start_matches('=').trim().to_string()),
            None => continue,
        };
        match key.as_str() {
            "host" => {
                if let Some(h) = current.take() {
                    hosts.push(h);
                }
                let alias = value.split_whitespace().next().unwrap_or("").to_string();
                if alias.is_empty() || alias.contains(['*', '?', '!']) {
                    current = None;
                } else {
                    current = Some(SshHost { alias: alias.clone(), hostname: alias, user: None, port: None });
                }
            }
            "match" => {
                if let Some(h) = current.take() {
                    hosts.push(h);
                }
            }
            "hostname" => {
                if let Some(h) = current.as_mut() {
                    h.hostname = value;
                }
            }
            "user" => {
                if let Some(h) = current.as_mut() {
                    h.user = Some(value);
                }
            }
            "port" => {
                if let Some(h) = current.as_mut() {
                    h.port = value.parse().ok();
                }
            }
            _ => {}
        }
    }
    if let Some(h) = current {
        hosts.push(h);
    }
    hosts
}

/// An alias from `~/.ssh/config`, alone or followed by a path (`web/srv/www`), as a URI.
pub fn resolve_alias(hosts: &[SshHost], input: &str) -> Option<String> {
    let input = input.trim();
    let (alias, path) = match input.find('/') {
        Some(i) => (&input[..i], &input[i..]),
        None => (input, "/"),
    };
    let host = hosts.iter().find(|h| h.alias == alias)?;
    Some(format!("{}{}", host.uri().trim_end_matches('/'), path))
}

/// Turn user input like `user@host:2222/srv` or `sftp://host/` into a URI.
pub fn parse_server(input: &str) -> Option<String> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }
    if input.contains("://") {
        return Some(input.to_string());
    }
    let (userhost, path) = match input.find('/') {
        Some(i) => (&input[..i], &input[i..]),
        None => (input, "/"),
    };
    let (user, hostport) = match userhost.rsplit_once('@') {
        Some((u, h)) => (Some(u), h),
        None => (None, userhost),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => (h, Some(p)),
        _ => (hostport, None),
    };
    if host.is_empty() {
        return None;
    }
    let mut uri = String::from("sftp://");
    if let Some(u) = user {
        uri.push_str(u);
        uri.push('@');
    }
    uri.push_str(host);
    if let Some(p) = port {
        uri.push(':');
        uri.push_str(p);
    }
    uri.push_str(path);
    Some(uri)
}

/// Mount the volume enclosing `file` if needed, prompting through `op`.
pub async fn ensure_mounted(file: &gio::File, op: &gtk::MountOperation) -> Result<(), glib::Error> {
    match file.mount_enclosing_volume_future(gio::MountMountFlags::NONE, Some(op)).await {
        Ok(()) => Ok(()),
        Err(e) if e.matches(gio::IOErrorEnum::AlreadyMounted) => Ok(()),
        Err(e) => Err(e),
    }
}

// ----- bookmarks (shared with the GTK file chooser) -----------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Bookmark {
    pub file: gio::File,
    pub name: String,
}

fn bookmarks_path() -> PathBuf {
    glib::user_config_dir().join("gtk-3.0/bookmarks")
}

pub fn bookmarks() -> Vec<Bookmark> {
    let Ok(text) = std::fs::read_to_string(bookmarks_path()) else { return Vec::new() };
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let (uri, name) = line.split_once(' ').unwrap_or((line, ""));
            let file = gio::File::for_uri(uri);
            let name = if name.is_empty() { crate::window::display_name(&file) } else { name.to_string() };
            Bookmark { file, name }
        })
        .collect()
}

fn write_bookmarks(list: &[Bookmark]) -> std::io::Result<()> {
    let path = bookmarks_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text: String = list.iter().map(|b| format!("{} {}\n", b.file.uri(), b.name)).collect();
    std::fs::write(path, text)
}

pub fn add_bookmark(file: &gio::File) -> std::io::Result<bool> {
    let mut list = bookmarks();
    if list.iter().any(|b| b.file.equal(file)) {
        return Ok(false);
    }
    list.push(Bookmark { file: file.clone(), name: crate::window::display_name(file) });
    write_bookmarks(&list).map(|_| true)
}

pub fn remove_bookmark(file: &gio::File) -> std::io::Result<()> {
    let list: Vec<Bookmark> = bookmarks().into_iter().filter(|b| !b.file.equal(file)).collect();
    write_bookmarks(&list)
}

pub fn is_bookmarked(file: &gio::File) -> bool {
    bookmarks().iter().any(|b| b.file.equal(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssh_config() {
        let cfg = "Host *\n  ForwardAgent yes\n\nHost web\n  HostName web.example.org\n  User deploy\n  Port 2222\n\nHost db backup\n  User root\nMatch all\n";
        let hosts = parse_ssh_config(cfg);
        assert_eq!(hosts.len(), 2);
        assert_eq!(hosts[0].uri(), "sftp://deploy@web.example.org:2222/");
        assert_eq!(hosts[1].alias, "db");
        assert_eq!(hosts[1].uri(), "sftp://root@db/");
    }

    #[test]
    fn includes_are_read_as_ssh_reads_them() {
        let root = std::env::temp_dir().join(format!("omafile-ssh-{}", std::process::id()));
        let ssh = root.join(".ssh");
        std::fs::create_dir_all(ssh.join("config.d")).unwrap();
        std::fs::write(ssh.join("config"), "Include config.d/*.conf\nInclude missing.conf\n\nHost web\n  HostName web.example.org\n").unwrap();
        std::fs::write(ssh.join("config.d/10-tunnel.conf"), "Host office\n  HostName office.example.org\n  ProxyCommand cloudflared access ssh --hostname %h\n  IdentityAgent ~/.bitwarden-ssh-agent.sock\n").unwrap();
        std::fs::write(ssh.join("config.d/20-db.conf"), "Host db\n  User root\n").unwrap();
        std::fs::write(ssh.join("config.d/notes.txt"), "Host nope\n").unwrap();
        let text = read_with_includes(&ssh.join("config"), &ssh, 0);
        let hosts = parse_ssh_config(&text);
        assert_eq!(hosts.iter().map(|h| h.alias.as_str()).collect::<Vec<_>>(), vec!["office", "db", "web"], "included files first, in name order; a missing include is skipped");
        assert_eq!(hosts[0].uri(), "sftp://office.example.org/");
        // A file that includes itself ends somewhere.
        std::fs::write(ssh.join("loop"), "Include loop\nHost l\n").unwrap();
        assert!(parse_ssh_config(&read_with_includes(&ssh.join("loop"), &ssh, 0)).iter().any(|h| h.alias == "l"));
        assert!(ssh_agent_socket(Some(root.join("no-such.sock").to_str().unwrap())).is_none(), "a chosen socket that is not there is not used");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn aliases_take_a_path() {
        let hosts = vec![SshHost { alias: "web".into(), hostname: "web.example.org".into(), user: Some("deploy".into()), port: Some(2222) }];
        assert_eq!(resolve_alias(&hosts, "web"), Some("sftp://deploy@web.example.org:2222/".into()));
        assert_eq!(resolve_alias(&hosts, " web/srv/www "), Some("sftp://deploy@web.example.org:2222/srv/www".into()));
        assert_eq!(resolve_alias(&hosts, "other/srv"), None);
        assert_eq!(resolve_alias(&hosts, "deploy@web"), None);
    }

    #[test]
    fn server_strings() {
        assert_eq!(parse_server("user@host").as_deref(), Some("sftp://user@host/"));
        assert_eq!(parse_server("host:2222/srv").as_deref(), Some("sftp://host:2222/srv"));
        assert_eq!(parse_server("ssh://x/").as_deref(), Some("ssh://x/"));
        assert_eq!(parse_server(""), None);
    }
}
