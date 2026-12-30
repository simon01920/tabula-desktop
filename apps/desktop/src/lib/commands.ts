// The only place the interface calls into Rust. One function per command.
import { invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./bindings/AppInfo";

export const appInfo = () => invoke<AppInfo>("app_info");
