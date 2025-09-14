use clap::Parser;
use std::fmt::{Display, Formatter, Write};
use std::fs::File;
use std::io::{BufRead, BufReader};
use myrust::Result;

#[derive(Parser)]
struct Args {
    #[arg(short = 'c')]
    count: bool,

    #[arg(short = 'l')]
    lines: bool,

    #[arg()]
    path: String,
}

#[derive(Debug)]
struct Count {
    path: String,
    bytes: Option<usize>,
    lines: Option<usize>,
    words: Option<usize>,
}

impl Count {
    fn new(path: String) -> Self {
        Self {
            path,
            bytes: None,
            lines: None,
            words: None,
        }
    }

    fn get_length(&self) -> usize {
        let mut l = 0usize;
        l = self.compare(l, self.bytes);
        l = self.compare(l, self.lines);
        l = self.compare(l, self.words);

        l
    }

    fn compare(&self, a: usize, b: Option<usize>) -> usize {
        if let Some(b) = b
            && b > a
        {
            return b;
        }
        a
    }

    fn write_number(&self, s: Option<usize>, l: usize, f: &mut Formatter<'_>) -> bool {
        if s.is_none() {
            return false;
        }

        write!(f, "{}", s.unwrap());

        true
    }
}

impl Display for Count {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let l = self.get_length();
        let mut b = false;

        b = b || self.write_number(self.lines, l, f);
        if b {
            f.write_str(" ")?;
        }
        b = b || self.write_number(self.words, l, f);
        if b {
            f.write_str(" ")?;
        }

        b = b || self.write_number(self.bytes, l, f);
        if b {
            f.write_str(" ")?;
        }

        f.write_str(self.path.as_str())?;

        Ok(())
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    let file = File::open(&args.path)?;
    let metadata = file.metadata()?;
    let (lines, words) = read_file(&file)?;

    let mut c = Count::new(args.path.clone());
    c.words = Some(words);
    c.lines = Some(lines);
    c.bytes = Some(metadata.len() as usize);

    println!("{:?}", c);
    println!("{}", c);

    Ok(())
}

fn read_file(file: &File) -> Result<(usize, usize)> {
    let mut lines = 0usize;
    let mut words = 0usize;

    let stream = BufReader::new(file);
    for res in stream.lines() {
        match res {
            Ok(line) => {
                lines += 1;
                let arr = line.split(" ");
                for str in arr {
                    if !str.is_empty() {
                        words += 1;
                    }
                }
            }
            Err(e) => return Err(anyhow::Error::new(e)),
        }
    }

    Ok((lines, words))
}
