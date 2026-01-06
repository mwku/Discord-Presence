# DCPresence

DCPresence is a simple Rust program that shows your Ghostty usage status in Discord using Rich Presence.  
It updates periodically while Ghostty is running and ensures only one instance runs at a time.

## Requirements

- Rust and Cargo installed: [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)  
- Discord desktop client running

**Note:** This is a personal project built for my own use. If you have suggestions for improvements or encounter any issues, feel free to open an issue or submit a pull request!

## Usage

1. Build the release version:
   ```bash
   cargo build --release
   ```

2. Add the following to your `~/.zshrc` to auto-start on terminal launch:
   ```zsh
   if [ -x your_path ]; then
       your_path &>/dev/null &
   fi
   ```
   and
   ```zsh
   export DCPRESENCE_APP_ID="your_discord_app_id"
   ```
   
   Replace the path with your actual build location.

3. Reload your shell configuration:
   ```bash
   source ~/.zshrc
   ```

The program will now automatically start when you open a new terminal and run in the background while Ghostty is active.
