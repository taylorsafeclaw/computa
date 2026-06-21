import { invoke, Channel } from "@tauri-apps/api/core";

/** Names of every Tauri command the webview may invoke. */
export const Commands = {
  injectText: "inject_text",
  startRecording: "start_recording",
  stopRecording: "stop_recording",
  startLocalRecording: "start_local_recording",
  stopLocalRecording: "stop_local_recording",
  setModelPath: "set_model_path",
  downloadModel: "download_model",
  getApiKey: "get_api_key",
  setApiKey: "set_api_key",
  getSettings: "get_settings",
  setSettings: "set_settings",
} as const;

/** Persisted user settings (provider selection + active model). */
export interface AppSettings {
  provider: "cloud" | "local";
  modelName: string;
}

/** Arguments for the `inject_text` command (mirrors the Rust signature). */
export interface InjectTextArgs {
  text: string;
}

/** Inject text at the cursor via the Rust core. */
export function injectText(text: string): Promise<void> {
  const args: InjectTextArgs = { text };
  // Pass a fresh object literal so it satisfies Tauri's `InvokeArgs`
  // (`Record<string, unknown>`), which a named interface type does not.
  return invoke(Commands.injectText, { ...args });
}

/** Start microphone capture; streams raw PCM bytes to `onAudio`. Returns sample rate (Hz). */
export function startRecording(onAudio: Channel<Uint8Array>): Promise<number> {
  return invoke<number>(Commands.startRecording, { onAudio });
}

/** Stop the active recording. Rejects if not currently recording. */
export function stopRecording(): Promise<void> {
  return invoke(Commands.stopRecording);
}

/** Start local mic capture; audio is buffered in Rust for Whisper transcription. */
export function startLocalRecording(): Promise<void> {
  return invoke(Commands.startLocalRecording);
}

/** Stop local recording, transcribe buffered audio, inject text at cursor. Returns transcript. */
export function stopLocalRecording(): Promise<string> {
  return invoke<string>(Commands.stopLocalRecording);
}

/** Set the path to the Whisper model file that local transcription should use. */
export function setModelPath(path: string): Promise<void> {
  return invoke(Commands.setModelPath, { path });
}

/** Download a named Whisper model (e.g. "tiny", "base") to the app data dir. Returns the path. */
export function downloadModel(name: string): Promise<string> {
  return invoke<string>(Commands.downloadModel, { name });
}

/** Read the Deepgram API key from the OS keychain. Returns null if not set. */
export function getApiKey(): Promise<string | null> {
  return invoke<string | null>(Commands.getApiKey);
}

/** Write (or clear) the Deepgram API key in the OS keychain. */
export function setApiKey(key: string): Promise<void> {
  return invoke(Commands.setApiKey, { key });
}

/** Read persisted settings from the app data dir. Returns defaults if not set. */
export function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>(Commands.getSettings);
}

/** Write settings to the app data dir. */
export function setSettings(settings: AppSettings): Promise<void> {
  return invoke(Commands.setSettings, { settings });
}
