//! Minimal stdlib loopback static HTTP/1.1 preview server with strict root boundary & symlink checks.

use crate::fs_safe::is_symlink_or_reparse;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use texel_core::tr;
use texel_core::{DiagResult, Diagnostic};

/// Background HTTP server for previewing a local output tree. Dropping it calls [`Self::stop`].
pub struct PreviewServer {
    addr: SocketAddr,
    stop_flag: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl PreviewServer {
    /// Serve `dist_dir` on the supplied `host` and `port`. Use `127.0.0.1` for
    /// local preview and port zero to request an available port. Library callers
    /// must enforce loopback binding themselves. The CLI checks its host argument.
    ///
    /// # Errors
    /// Returns `E0003` if binding fails or the local address cannot be read.
    pub fn start(dist_dir: PathBuf, host: &str, port: u16) -> DiagResult<Self> {
        let bind_addr = format!("{host}:{port}");
        let listener = TcpListener::bind(&bind_addr).map_err(|e| {
            Box::new(Diagnostic::error(
                "E0003",
                tr!(
                    format,
                    "无法绑定预览服务器地址 {bind_addr}：{e}",
                    "Cannot bind preview server to {bind_addr} ({e})",
                    "プレビューサーバーを {bind_addr} にバインドできません（{e}）"
                ),
                None,
            ))
        })?;
        let addr = listener.local_addr().map_err(|e| {
            Box::new(Diagnostic::error(
                "E0003",
                tr!(
                    format,
                    "无法读取预览服务器本地地址：{e}",
                    "Cannot read the preview server address ({e})",
                    "プレビューサーバーのアドレスを取得できません（{e}）"
                ),
                None,
            ))
        })?;
        let stop_flag = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop_flag);

        let handle = thread::spawn(move || {
            for stream in listener.incoming() {
                if thread_stop.load(Ordering::Relaxed) {
                    break;
                }
                if let Ok(mut sock) = stream {
                    handle_connection(&mut sock, &dist_dir);
                }
            }
        });

        Ok(Self {
            addr,
            stop_flag,
            handle: Some(handle),
        })
    }

    /// Return the actual bound port, including one assigned by the operating system.
    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    /// Format the HTTP root URL using the listener's bound IP address and port.
    pub fn url(&self) -> String {
        format!("http://{}:{}/", self.addr.ip(), self.addr.port())
    }

    /// Request shutdown, wake the listener and wait for the serving thread to finish.
    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(self.addr);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for PreviewServer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn handle_connection(stream: &mut TcpStream, dist_dir: &Path) {
    let mut buf = [0u8; 4096];
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    if n == 0 {
        return;
    }
    let req = String::from_utf8_lossy(&buf[..n]);
    let Some(first_line) = req.lines().next() else {
        return;
    };
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("/");
    if method != "GET" && method != "HEAD" {
        write_response(
            stream,
            "405 Method Not Allowed",
            "text/plain; charset=utf-8",
            b"Method Not Allowed",
            method == "HEAD",
        );
        return;
    }

    let path_only = raw_target.split(['?', '#']).next().unwrap_or("/");
    let decoded = percent_decode(path_only);
    let trimmed = decoded.trim_start_matches('/');
    let rel = if trimmed.is_empty() {
        "index.html"
    } else {
        trimmed
    };

    let Some(file_path) = safe_dist_file(dist_dir, rel) else {
        write_response(
            stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            b"Not Found",
            method == "HEAD",
        );
        return;
    };

    let mime = mime_for_path(&file_path);
    if mime.starts_with("video/") {
        let range = req
            .lines()
            .skip(1)
            .take_while(|s| !s.is_empty())
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("range").then_some(value.trim())
            });
        let Ok(file) = fs::File::open(&file_path) else {
            write_response(
                stream,
                "404 Not Found",
                "text/plain",
                b"Not Found",
                method == "HEAD",
            );
            return;
        };
        let _ = serve_video(stream, file, mime, range, method == "HEAD");
        return;
    }
    match fs::read(&file_path) {
        Ok(bytes) => {
            write_response(stream, "200 OK", mime, &bytes, method == "HEAD");
        }
        Err(_) => {
            write_response(
                stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                b"Not Found",
                method == "HEAD",
            );
        }
    }
}

// Return a half-open interval, including open-ended and suffix ranges.
fn video_range(spec: &str, len: u64) -> Option<(u64, u64)> {
    let (left, right) = spec.split_once('-')?;
    let (start, end) = if left.is_empty() {
        (len.saturating_sub(right.parse().ok()?), len)
    } else {
        let last = if right.is_empty() {
            len
        } else {
            right.parse::<u64>().ok()?.saturating_add(1).min(len)
        };
        (left.parse().ok()?, last)
    };
    (start < end).then_some((start, end))
}

fn serve_video(
    stream: &mut TcpStream,
    mut file: fs::File,
    mime: &str,
    range: Option<&str>,
    head: bool,
) -> std::io::Result<()> {
    let len = file.metadata()?.len();
    let spec = range
        .and_then(|s| s.strip_prefix("bytes="))
        .filter(|s| !head && !s.contains(','));
    let (status, size, extra) = if let Some(spec) = spec {
        let Some((start, end)) = video_range(spec, len) else {
            return write!(
                stream,
                "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{len}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
        };
        file.seek(SeekFrom::Start(start))?;
        (
            "206 Partial Content",
            end - start,
            format!("Content-Range: bytes {start}-{}/{len}\r\n", end - 1),
        )
    } else {
        ("200 OK", len, String::new())
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nAccept-Ranges: bytes\r\n{extra}Content-Length: {size}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n"
    )?;
    if !head {
        std::io::copy(&mut file.take(size), stream)?;
    }
    Ok(())
}

fn safe_dist_file(dist_dir: &Path, rel: &str) -> Option<PathBuf> {
    if rel.contains('\\') || rel.contains('\0') {
        return None;
    }
    let canon_root = dist_dir.canonicalize().ok()?;
    let mut cur = canon_root.clone();
    for seg in rel.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return None;
        }
        cur.push(seg);
        let meta = fs::symlink_metadata(&cur).ok()?;
        if is_symlink_or_reparse(&meta) {
            return None;
        }
    }
    let canon = cur.canonicalize().ok()?;
    if !canon.starts_with(&canon_root) || !canon.is_file() {
        return None;
    }
    Some(canon)
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((h << 4) | l);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn mime_for_path(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "webm" => "video/webm",
        "mp4" => "video/mp4",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        _ => "application/octet-stream",
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    if !head_only {
        let _ = stream.write_all(body);
    }
    let _ = stream.flush();
}
