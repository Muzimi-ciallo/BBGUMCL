use regex::Regex;
use sjmcl_types::error::BGUMCLResult;
use std::io::{BufRead, Seek, Write};
use std::sync::LazyLock;
use zip::{ZipWriter, write::SimpleFileOptions};

// Drop whole credential-bearing lines: headers and quoted values may contain spaces.
static SENSITIVE: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(
  r"(?i)(?:\b(?:authorization|cookie|set-cookie|bearer|password|passwd|session|token|client_secret|api[_-]?key)\b|(?:access|refresh|device|user|id)[_-]?(?:token|code)\b|eyJ[\w-]+\.[\w-]+\.[\w-]+)"
).unwrap()
});
static HOME: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(
    r"(?i)(?:[a-z]:[\\/](?:users|documents and settings)[\\/]|/(?:home|users)/)[^\\/\r\n]+",
  )
  .unwrap()
});

pub fn sanitize_line(line: &str, token: &str) -> String {
  if SENSITIVE.is_match(line) {
    return "[private data removed]".into();
  }
  let text = HOME.replace_all(line, "<home>");
  if token.is_empty() {
    text.into_owned()
  } else {
    text.replace(token, "***")
  }
}

// Only these two entries can be created. Never interpret a log line as a file path.
pub fn write_diagnostics<R: BufRead, W: Write + Seek>(
  input: R,
  output: W,
  summary: &serde_json::Value,
) -> BGUMCLResult<()> {
  let mut zip = ZipWriter::new(output);
  let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
  zip.start_file("versions.json", options)?;
  zip.write_all(&serde_json::to_vec_pretty(summary)?)?;
  zip.start_file("game.log", options)?;
  for line in input.lines() {
    let line = line?;
    if line.contains("#@!@#") || line.contains("[CHAT]") {
      continue;
    }
    writeln!(zip, "{}", sanitize_line(&line, ""))?;
  }
  zip.finish()?;
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::{Cursor, Read};
  #[test]
  fn filters_game_credentials_and_preserves_diagnostics() {
    for text in [
      "--accessToken test",
      "Authorization: Bearer test",
      "cookie: test",
      "refresh_token=test",
      r#"{"device_code":"test"}"#,
      "password=test",
      "eyJfoo.abc.def",
    ] {
      assert_eq!(sanitize_line(text, ""), "[private data removed]");
    }
    assert_eq!(
      sanitize_line("mod echoed abc123 twice abc123", "abc123"),
      "mod echoed *** twice ***"
    );
    assert_eq!(
      sanitize_line(r"C:\Users\Example\mods\a.jar", ""),
      r"<home>\mods\a.jar"
    );
    assert_eq!(
      sanitize_line("java.lang.IllegalStateException", ""),
      "java.lang.IllegalStateException"
    );
  }
  #[test]
  fn diagnostic_zip_has_only_safe_entries() {
    let input=b"[CHAT] private\n#@!@# Game crashed! Crash report saved to: #@!@# Cargo.toml\nAuthorization: secret\nUseful exception\n";
    let mut out = Cursor::new(Vec::new());
    write_diagnostics(&input[..], &mut out, &serde_json::json!({"javaMajor":21})).unwrap();
    let mut zip = zip::ZipArchive::new(out).unwrap();
    assert_eq!(zip.len(), 2);
    assert!(zip.by_name("versions.json").is_ok());
    let mut log = String::new();
    zip
      .by_name("game.log")
      .unwrap()
      .read_to_string(&mut log)
      .unwrap();
    assert_eq!(log, "[private data removed]\nUseful exception\n");
  }
}
