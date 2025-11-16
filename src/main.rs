mod ui;

use std::fmt::format;
use std::os::unix::fs::MetadataExt;
use std::process::Command;
use std::u16;
use colored::*;
use tabled::builder::Builder;
use tabled::tables;
use users::*;
use std::fs;
use std::env;
use crate::ui::Tui;
use ratatui::crossterm::event::{self, Event, KeyCode};

use regex::Regex;

fn strip_ansi(s: &str) -> String {
    let re = Regex::new(r"\x1b\[[0-9;]*m").unwrap();
    re.replace_all(s, "").to_string()
}


fn mode_format(num: &u32) -> String {
  let mut str = String::new();
  str.push(if num & 0o400 != 0 { 'r' } else { '-' });
  str.push(if num & 0o200 != 0 { 'w' } else { '-' });
  str.push(if num & 0o100 != 0 { 'x' } else { '-' });

  str.push(if num & 0o040 != 0 { 'r' } else { '-' });
  str.push(if num & 0o020 != 0 { 'w' } else { '-' });
  str.push(if num & 0o010 != 0 { 'x' } else { '-' });

  str.push(if num & 0o004 != 0 { 'r' } else { '-' });
  str.push(if num & 0o002 != 0 { 'w' } else { '-' });
  str.push(if num & 0o001 != 0 { 'x' } else { '-' });

  str

}

fn lsl_command() -> String {
  let mut builder = Builder::new();

  builder.push_record([
    strip_ansi("Name"),
    strip_ansi("Type"),
    strip_ansi("Target"),
    strip_ansi("Read Only"),
    strip_ansi("Mode"),
    strip_ansi("Num Links"),
    strip_ansi("Inode"),
    strip_ansi("User"),
    strip_ansi("Group"),
    strip_ansi("Size"),
  ]);


  for entry in fs::read_dir(".").unwrap() {
    let entries = entry.unwrap();
    let meta = entries.metadata().unwrap();

    let filename = entries.file_name().to_str().unwrap().to_string();
    let size = meta.len();
    let file_type = if meta.is_dir() { "Dir" } else { "File" };

    let inode = meta.ino();
    let uid = meta.uid();
    let gid = meta.gid();

    let num_links = meta.nlink();
    let mode = mode_format(&meta.mode());
    let read_only = meta.permissions().readonly();

    let user = get_user_by_uid(uid).map(|u| u.name().to_string_lossy().into_owned()).unwrap_or("unknown".into());
    let group = get_group_by_gid(gid).map(|g| g.name().to_string_lossy().into_owned()).unwrap_or("unknown".into());

    let main_file_name = if meta.is_dir() {
      filename.green().bold().to_string()
    } else {
      filename.white().bold().to_string()
    };

    let mut target = String::new();
    if meta.file_type().is_symlink() {
      target = fs::read_link(entries.path()).unwrap().to_string_lossy().into_owned();
    }

    builder.push_record([strip_ansi(&main_file_name), file_type.to_string(), target, read_only.to_string(), mode.to_string(), num_links.to_string(), inode.to_string(), user, group, size.to_string()]);
  }

  let mut table = builder.build();
  let main_table = table.with(tabled::settings::Style::modern()).with(tabled::settings::Alignment::left());

  main_table.to_string()
}

fn lsa_command() -> String {
  let mut builder = Builder::default();

  builder.push_record([
    strip_ansi("Name"),
    strip_ansi("Type"),
    strip_ansi("Size"),
  ]);

  for entry in fs::read_dir(".").unwrap() {
    let entries = entry.unwrap();
    let meta = entries.metadata().unwrap();

    let size = meta.len().to_string();
    let file_type = if meta.is_dir() { "Dir" } else { "File" };

    let filename = entries.file_name().to_str().unwrap().to_string();

    let main_file_name = if meta.is_dir() {
      filename.green().bold().to_string()
    } else {
      filename.white().to_string()
    };

    builder.push_record([strip_ansi(&main_file_name), file_type.to_string(), size]);

  }
  let mut table = builder.build();
  let main_table = table.with(tabled::settings::Style::modern()).with(tabled::settings::Alignment::left());

  main_table.to_string()
}

fn tabled_directory() -> String{
  let mut builder = Builder::default();

  builder.push_record([
    strip_ansi("Name"),
    strip_ansi("Type"),
    strip_ansi("Size"),
  ]);

  for entry in fs::read_dir(".").unwrap() {
    let entries = entry.unwrap();
    let meta = entries.metadata().unwrap();

    let filename = entries.file_name().to_str().unwrap().to_string();
    let file_tyoe = if meta.is_dir() { "Dir" } else { "File" };
    let size = meta.len().to_string();

    let main_file_name = if meta.is_dir() {
      filename.green().bold().to_string()
    } else {
      filename.white().to_string()
    };

    builder.push_record([strip_ansi(&main_file_name), file_tyoe.to_string(), size]);
  }

  let mut table = builder.build();
  let main_table = table.with(tabled::settings::Style::modern()).with(tabled::settings::Alignment::left());

  main_table.to_string()
}

fn make_dir(name: &str) -> String {
  match fs::create_dir(name) {
    Ok(_) => format!("A new directory is created. {}", name),
    Err(e) => format!("An error occured. {}", e),
  }
}

fn remove_dir(name: &str) -> String {
  match fs::remove_dir(name) {
     Ok(_) => "The directory is removed.".to_string(),
     Err(e) => format!("Error: {}", e)
  }
}
fn main() {
    let mut tui = Tui::new();
    let mut input = String::new();
    let mut output = String::new();

    loop {
        tui.draw(&output, &input);

        if event::poll(std::time::Duration::from_millis(10)).unwrap() {
            match event::read().unwrap() {
                Event::Key(key) => match key.code {
                    KeyCode::Char(c) => input.push(c),

                    KeyCode::Backspace => {
                        input.pop();
                    }

                    KeyCode::Enter => {
                        let cmd = input.trim().to_string();

                        match cmd.trim() {
                          "exit" => break,
                          "clear" => {
                            output.clear();
                            tui.scroll = 0;
                          }

                          "ls" => {
                            output.push_str(&tabled_directory());
                            output.push('\n');
                          }

                          "ls -a" => {
                            output.push_str(&lsa_command());
                            output.push('\n');
                          }

                          "ls -l" => {
                            output.push_str(&lsl_command());
                            output.push('\n');
                          }

                          _ if cmd.trim().contains("mkdir ") => {
                            let dir = cmd.trim().strip_prefix("mkdir ").unwrap().trim();
                            output.push_str(&make_dir(dir));
                            output.push('\n');
                          }

                          _ if cmd.trim().contains("rmdir ") => {
                            let dir = cmd.trim().strip_prefix("rmdir ").unwrap().trim();
                            output.push_str(&remove_dir(dir));
                            output.push('\n');
                          }

                          _ if cmd.trim().contains("cd ") => {
                            let dir = cmd.trim().strip_prefix("cd ").unwrap().trim();
                            env::set_current_dir(dir);

                            match env::set_current_dir(dir) {
                              Ok(_) => output.push_str(""),
                              Err(e) => output.push_str("An error eoocured."),
                            }
                          }

                          _ if !cmd.trim().is_empty() => {
                              let parts: Vec<&str> = cmd.trim().split_whitespace().collect();
                              let cmds = parts[0];
                              let args = &parts[1..];

                              match Command::new(cmds).args(args).output() {
                                  Ok(result) => {
                                      let stdout = String::from_utf8_lossy(&result.stdout);
                                      let stderr = String::from_utf8_lossy(&result.stderr);

                                      output.clear();

                                      if !stdout.trim().is_empty() {
                                          output.push_str(stdout.trim());
                                          output.push('\n');
                                      }

                                      if !stderr.trim().is_empty() {
                                          output.push_str(stderr.trim());
                                          output.push('\n');
                                      }

                                  }

                                  Err(e) => {
                                      output.clear();
                                      output.push_str(&format!("An error occurred during execution: {} \n", e));
                                  }
                              }
                          }

                          _ => {}
                        }

                        input.clear();
                    }

                    KeyCode::Esc => {
                        break;
                    }

                    KeyCode::Up => {
                      if tui.scroll > 0 {
                        tui.scroll -= 1;
                      }
                    }

                    KeyCode::Down => {
                      tui.scroll += 1
                    }

                    KeyCode::PageUp => {
                      if tui.scroll >= 10 {
                        tui.scroll -= 10;
                      } else {
                        tui.scroll = 0;
                      }
                    }

                    KeyCode::PageDown => {
                      tui.scroll += 10;
                    }

                    KeyCode::Home => {
                      tui.scroll = 0;
                    }

                    KeyCode::End => {
                      tui.scroll = u16::MAX;
                    }

                    _ => {}
                },

                _ => {}
            }
        }
    }

    tui.cleanup();
}
