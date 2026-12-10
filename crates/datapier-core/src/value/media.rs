//! 识别图片类型，保留原始字节供宿主解码。
use crate::model::{AppError, Result};
use std::io::{self, Write};

const MAX_SVG: usize = 256 * 1024;

/// 返回由宿主负责解码的图片 MIME 类型。
pub fn image_mime(data: &[u8]) -> Result<&'static str> {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Ok("image/png");
    }
    if data.starts_with(b"\xff\xd8\xff") {
        return Ok("image/jpeg");
    }
    if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        return Ok("image/gif");
    }
    if data.len() >= 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        return Ok("image/webp");
    }
    if let Ok(text) = std::str::from_utf8(data) {
        let mut rest = text.trim_start_matches('\u{feff}').trim_start();
        loop {
            if rest.starts_with("<?") {
                let Some(end) = rest.find("?>") else { break };
                rest = rest[end + 2..].trim_start();
            } else if rest.starts_with("<!--") {
                let Some(end) = rest.find("-->") else { break };
                rest = rest[end + 3..].trim_start();
            } else if rest.starts_with("<!DOCTYPE") {
                let mut quote = None;
                let mut depth = 0usize;
                let mut end = None;
                for (index, c) in rest.char_indices() {
                    if let Some(q) = quote {
                        if c == q {
                            quote = None;
                        }
                    } else {
                        match c {
                            '\'' | '"' => quote = Some(c),
                            '[' => depth += 1,
                            ']' => depth = depth.saturating_sub(1),
                            '>' if depth == 0 => {
                                end = Some(index);
                                break;
                            }
                            _ => {}
                        }
                    }
                }
                let Some(end) = end else { break };
                rest = rest[end + 1..].trim_start();
            } else {
                break;
            }
        }
        if let Some(root) = rest.strip_prefix('<') {
            let name = root
                .split(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')
                .next()
                .unwrap_or("");
            if name.len() < root.len()
                && (name == "svg"
                    || name
                        .strip_suffix(":svg")
                        .is_some_and(|prefix| !prefix.is_empty()))
            {
                if data.len() > MAX_SVG {
                    return Err(AppError::new("resource_limit", "SVG 超过 256 KiB 限制"));
                }
                return Ok("image/svg+xml");
            }
        }
    }
    Err(AppError::new("unsupported_format", "不支持的图片格式"))
}

pub(super) struct BoundedWriter {
    data: Vec<u8>,
    max: usize,
    exceeded: bool,
}
impl BoundedWriter {
    pub(super) fn new(max: usize) -> Self {
        Self {
            data: Vec::new(),
            max,
            exceeded: false,
        }
    }
    pub(super) fn exceeded(&self) -> bool {
        self.exceeded
    }
    pub(super) fn into_inner(self) -> Vec<u8> {
        self.data
    }
}
impl Write for BoundedWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.max.saturating_sub(self.data.len()) {
            self.exceeded = true;
            return Err(io::Error::other("输出超过预算"));
        }
        self.data.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
