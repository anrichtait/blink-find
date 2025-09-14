use std::process::{Command, Stdio};
use crate::config::Config;

/*          Spec:
*
*   purpose: provide a fast string searcher across many files
*   design: get list of files and dirs to ripgrep in (config fav and exclude)
*   ext deps: ripgrep
*   
*
*/
pub fn run(config: &Config) -> Result<(), Box<dyn std::error::Error>> {


}

// 
#[cfg(test)]
mod tests {

}
