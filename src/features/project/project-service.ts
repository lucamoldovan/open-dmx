import { invoke } from "@tauri-apps/api/core";

/** Typed native project persistence boundary. */
export async function validateProjectDocument<T>(document: T): Promise<void> {
  await invoke("validate_project_document", { document });
}

export async function loadProjectDocument<T>(path: string): Promise<T> {
  return invoke<T>("load_project_document", { path });
}

export async function saveProjectDocument<T>(path: string, document: T): Promise<void> {
  await invoke("save_project_document", { path, document });
}
