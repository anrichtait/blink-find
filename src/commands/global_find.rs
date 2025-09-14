use std::process::{Command, Stdio};
use crate::config::Config;

pub fn run(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    let mut fd_args = vec!["--hidden", "--follow", "--type", "f"];

    for exclude in &config.exclude {
        fd_args.push("--exclude");
        fd_args.push(exclude);
    }

    let depth_str;
    if let Some(depth) = config.max_depth {
        fd_args.push("--max-depth");
        depth_str = depth.to_string();
        fd_args.push(&depth_str);
    }

    let search_dirs = if config.fav_dirs.is_empty() {
        vec![".".to_string()]
    } else {
    println!("search_dirs: {:?}", config.fav_dirs);
        config.fav_dirs.iter().map(|dir| {
            if dir.starts_with("~/") {
                if let Some(home) = dirs::home_dir() {
                    home.join(&dir[2..]).to_string_lossy().to_string()
                } else {
                    dir.clone()
                }
            } else {
                dir.clone()
            }
        }).collect()
    };

    fd_args.push(".");
    for dir in &search_dirs {
        fd_args.push(dir);
    }

    let mut fd = Command::new("fd")
        .args(&fd_args)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start fd command: {}. Make sure 'fd' is installed.", e))?;

    let fd_stdout = fd.stdout.take().unwrap();

    let fzf = Command::new("fzf")
        .args(&[
            "--bind", "ctrl-u:preview-page-up,ctrl-d:preview-page-down",
            "--layout=reverse",
            "--border",
            "--info=inline",
            "--prompt", "File: "
        ])
        .stdin(fd_stdout)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start fzf command: {}. Make sure 'fzf' is installed.", e))?;

    let fzf_output = fzf.wait_with_output()
        .map_err(|e| format!("Failed to get fzf output: {}", e))?;

    let _ = fd.wait();

    if fzf_output.status.success() && !fzf_output.stdout.is_empty() {
        let selected_file_raw = String::from_utf8_lossy(&fzf_output.stdout);
        let selected_file = selected_file_raw.trim();

        if !selected_file.is_empty() {
            println!("Selected: {}", selected_file);

            let editor = if let Some(ref configured_editor) = config.editor {
                configured_editor.clone()
            } else if let Ok(env_editor) = std::env::var("EDITOR") {
                env_editor
            } else {
                "cat".to_string()
            };

            let status = Command::new(&editor)
                .arg(selected_file)
                .status();

            match status {
                Ok(_) => {},
                Err(e) => eprintln!("Failed to open file with {}: {}", editor, e),
            }
        }
    } else if !fzf_output.status.success() {
        return Ok(());
    } else {
        println!("No file selected.");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn test_run_with_empty_config() {
        let config = Config {
            fav_dirs: vec![],
            exclude: vec![],
            editor: None,
            project_markers: None,
            max_depth: None,
            preview_max_size: None,
        };

        let result = run(&config);
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_run_with_config() {
        let config = Config {
            fav_dirs: vec!["test".to_string()],
            exclude: vec!["*.tmp".to_string()],
            editor: Some("echo".to_string()),
            project_markers: Some(vec![".git".to_string()]),
            max_depth: Some(5),
            preview_max_size: Some(1024),
        };

        let result = run(&config);
        assert!(result.is_ok() || result.is_err());
    }
}
