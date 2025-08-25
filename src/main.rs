extern crate clap;

use clap::Parser;
use clap::error::Result;

use hyprland::ctl::output;
use serde::{Deserialize, Serialize};

use hyprland::data::Monitors;
use hyprland::shared::HyprData;

use std::collections::HashMap;
use std::io::BufRead;

use std::io::{Error, ErrorKind};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuff};
use std::process::{Command, Output};

use regex::Regex;

use which::which;

#[derive(Parser)]
pub struct Args {
    name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Monitor {
    pub name: String,
    pub resolution: String,
    pub coord: String,
}

impl Default for Monitor {
    fn default() -> Monitor {
        Monitor {
            name: String::from("eDP-1"),
            resolution: String::from("1920x1080@60.00000"),
            coord: String::from("0x0"),
        }
    }
}

fn main() -> Result<()> {
    let _args = Args::parse();

    let _monitor_static: &'static str = "env=GDK_SCALE,1\nmonitor=eDP-1,preffered,0x0,1";

    let _layout_options = HashMap::from([
        ("hl", "monitor=HDMI-A-2,prefered,1920x0,0"),
        ("hr", "monitor=HDMI-A-2,prefered,-1920x0,0"),
        ("vu", "monitor=HDMI-A-2,prefered,-1920x0,0"),
        ("vd", "monitor=HDMI-A-2,prefered,-1920x0,0"),
    ]);

    let _ = get_monitor_sizes();

    Ok(())
}

fn get_monitor_sizes() -> Vec<Monitor> {
    let re =
        Regex::new("^([[:graph:]]{1,}|[[:punct:]]{1,})|(\\s[at]{2}\\s)|([[:print:]]{1,})").unwrap();

    let mut monitor_vector = Vec::new();
    let mut monitor_number = 0;

    match exec("hyprctl monitors", get_pwd(None).as_path()) {
        Ok(o) => {
            let output = match String::from_utf8(o.stdout) {
                Ok(output) => output,
                Err(err) => {
                    println!("Error parsing hyprctl output: {err}");
                    std::process::exit(1);
                }
            };

            let temp_monitor = Monitor::default();
            let input = &output;
            for line in input.lines() {
                let line_split = line.splitn(2, ' ');
                while line_split.next() != None {
                    let line_split_temp = line_split.next();
                    if line_split_temp.unwrap() == "Monitor" {
                        temp_monitor.name = String::from(line_split_temp.unwrap());
                    }
                    line_split.next();

                    // REGEX: "(^\d{4}[x]\d{4}[@]\d{2}.\d{5})|(?:\s[at]{2}\s)|([[:alnum:]]|[[:punct:]])"gmx
                    // REGEX(BETTER):
                }
            }

            monitor_vector.push(temp_monitor);
            return monitor_vector;
        }
    }
}

pub fn exec(cmd: &str, cwd: &Path) -> Result<Output, Error> {
    match which(cmd.split(' ').next().unwrap()) {
        Ok(_) => (),
        Err(_) => {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("Could not find specified command: {}", cmd),
            ));
        }
    }
    if !cwd.exists() {
        return Err(Error::new(ErrorKind::Other, "Specified path is invalid!"));
    }
    if !cwd.is_dir() {
        return Err(Error::new(
            ErrorKind::Other,
            "Specified path is not a directory",
        ));
    }
    if cfg!(target_os = "windows") {
        return Command::new("cmd")
            .current_dir(&cwd.as_os_str())
            .args(["/C", cmd])
            .output();
    } else {
        return Command::new("sh")
            .current_dir(&cwd.as_os_str())
            .arg("-c")
            .arg(cmd)
            .output();
    };
}

pub fn get_pwd(dir: Option<&Path>) -> PathBuf {
    let pwd = match std::env::current_dir() {
        Ok(v) => PathBuff::from(v),
        Err(err) => panic!("Couldn't find currentdir: {}", err),
    };
}
