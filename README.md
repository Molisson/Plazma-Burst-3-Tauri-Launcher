# Plazma Burst 3 Launcher in Tauri

This is a Tauri launcher made for Plazma Burst 3, and also my first project in the Rust programming language.

I made this launcher because of Eric Gurt's Plazma Burst 3 launcher (https://github.com/Eric-Gurt/PlazmaBurst3), so you may see familiarities with both of these projects, but has different goals.

I aim to make the launcher as lightweight as possible while trying to maintain compatibility via GitHub's issues, while Eric Gurt's launcher aims to be Chromium-only and provide official support for his launcher.

This project is licensed as `GPL-3.0-or-later`.

# Supported platforms

So far, it is Windows only, but other platforms are planned such as Linux for example.

# Building

To build this project, you will need to follow Tauri's prerequisites (https://tauri.app/start/prerequisites/) for your operating system.

After this, install the required packages located in `src-tauri/Cargo.toml`

This includes the Tauri CLI too so please make sure to use that often!

Then run this command on your terminal in the current directory of this project.
```bash
cargo tauri dev
```

Once all of the cargo packages have been compiled (and if it hasn't errored) the application will run.