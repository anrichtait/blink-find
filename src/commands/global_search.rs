use std::process::{Command, Stdio};
use crate::config::Config;

/// Global string search using ripgrep and fzf
/// Searches for content across files in configured directories
pub fn run(config: &Config, pattern: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let mut rg_args = vec!["--line-number", "--with-filename", "--color", "always"];

    // Store formatted exclude patterns so they live long enough
    let exclude_patterns: Vec<String> = config.exclude.iter()
        .map(|exclude| format!("!{}", exclude))
        .collect();

    // Add exclusion patterns
    for exclude_pattern in &exclude_patterns {
        rg_args.push("--glob");
        rg_args.push(exclude_pattern);
    }

    // Set max depth if configured
    let depth_str;
    if let Some(depth) = config.max_depth {
        rg_args.push("--max-depth");
        depth_str = depth.to_string();
        rg_args.push(&depth_str);
    }

    // Add pattern to search for
    let search_pattern = pattern.unwrap_or(".");
    rg_args.push(search_pattern);

    // Determine search directories
    let search_dirs = if config.fav_dirs.is_empty() {
        vec![".".to_string()]
    } else {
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

    // Add search directories to ripgrep args
    for dir in &search_dirs {
        rg_args.push(dir);
    }

    let mut rg = Command::new("rg")
        .args(&rg_args)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start ripgrep command: {}. Make sure 'rg' (ripgrep) is installed.", e))?;

    let rg_stdout = rg.stdout.take().unwrap();

    let fzf = Command::new("fzf")
        .args(&[
            "--ansi",
            "--bind", "ctrl-u:preview-page-up,ctrl-d:preview-page-down",
            "--layout=reverse",
            "--border",
            "--info=inline",
            "--prompt", "Search: ",
            "--delimiter", ":",
            "--preview", "echo {} | cut -d: -f1-2 | xargs -I{} sh -c 'bat --color=always --highlight-line $(echo {} | cut -d: -f2) $(echo {} | cut -d: -f1) 2>/dev/null || cat $(echo {} | cut -d: -f1)'",
            "--preview-window", "right:50%:wrap:+{2}-/2",
        ])
        .stdin(rg_stdout)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start fzf command: {}. Make sure 'fzf' is installed.", e))?;

    let fzf_output = fzf.wait_with_output()
        .map_err(|e| format!("Failed to get fzf output: {}", e))?;

    let _ = rg.wait();

    if fzf_output.status.success() && !fzf_output.stdout.is_empty() {
        let selected_raw = String::from_utf8_lossy(&fzf_output.stdout);
        let selected = selected_raw.trim();

        if !selected.is_empty() {
            // Parse the selected result (format: filename:line_number:content)
            if let Some((file_and_line, _)) = selected.split_once(':') {
                if let Some((filename, line_num)) = file_and_line.rsplit_once(':') {
                    println!("Selected: {}:{}", filename, line_num);

                    let editor = if let Some(ref configured_editor) = config.editor {
                        configured_editor.clone()
                    } else if let Ok(env_editor) = std::env::var("EDITOR") {
                        env_editor
                    } else {
                        "cat".to_string()
                    };

                    // Try to open with line number support for common editors
                    let status = if editor.contains("vim") || editor.contains("nvim") {
                        Command::new(&editor).args(&[&format!("+{}", line_num), filename]).status()
                    } else if editor.contains("code") {
                        Command::new(&editor).args(&["--goto", &format!("{}:{}", filename, line_num)]).status()
                    } else {
                        Command::new(&editor).arg(filename).status()
                    };

                    match status {
                        Ok(_) => {},
                        Err(e) => eprintln!("Failed to open file with {}: {}", editor, e),
                    }
                }
            }
        }
    } else if !fzf_output.status.success() {
        // User canceled (Ctrl+C), exit gracefully
        return Ok(());
    } else {
        println!("No match selected.");
    }

    Ok(())
}
