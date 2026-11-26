#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // `observer --mcp`: geen venster, alleen de MCP-server op stdin/stdout (voor Claude Desktop e.d.).
    if observer_lib::run_mcp_if_requested() {
        return;
    }
    observer_lib::run()
}
