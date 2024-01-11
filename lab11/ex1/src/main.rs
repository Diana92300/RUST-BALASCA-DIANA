use std::fs::File;
use std::io::{Result, Write};

struct MyWriter {
    file: File,
}

impl MyWriter {
    fn new(file: File) -> MyWriter {
        MyWriter { file }
    }
}

impl Write for MyWriter {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        let mut duplicated_data = Vec::new();
        for &byte in buf {
            duplicated_data.extend_from_slice(&[byte, byte]);
        }

        match self.file.write(&duplicated_data) {
            Ok(bytes_written) => Ok(bytes_written / 2),
            Err(e) => Err(e),
        }
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        for &byte in buf {
            let duplicated = [byte, byte];
            self.file.write_all(&duplicated)?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        self.file.flush()
    }
}

fn main() -> Result<()> {
    let mut writer = MyWriter::new(File::create("a.txt")?);
    writer.write_all(b"abc")?;

    Ok(())
}
