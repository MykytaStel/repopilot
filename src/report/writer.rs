use std::fs;
use std::io::{self, Write};
use std::path::Path;

pub fn write_report(content: &str, output_path: Option<&Path>) -> io::Result<()> {
    match output_path {
        Some(path) => write_to_file(content, path),
        None => write_to_stdout(content),
    }
}

fn write_to_file(content: &str, path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, content)
}

fn write_to_stdout(content: &str) -> io::Result<()> {
    write_to_stream(content, io::stdout().lock())
}

fn write_to_stream(content: &str, mut stream: impl Write) -> io::Result<()> {
    writeln!(stream, "{content}")?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_stream_preserves_trailing_newline() {
        let mut output = Vec::new();
        write_to_stream("report", &mut output).unwrap();
        assert_eq!(output, b"report\n");
    }

    struct ClosedStream;

    impl Write for ClosedStream {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn report_stream_propagates_broken_pipe_without_panicking() {
        let error = write_to_stream("report", ClosedStream).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
    }
}
