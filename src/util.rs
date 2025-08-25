use std::io::BufReader;
use std::io::{Error, ErrorKind};
use std::os::unix::net::UnixStream;
use std::path::{Path, pathbuff};

use which::which;

pub fn exec(cmd: &str, cwd:&Path){};
