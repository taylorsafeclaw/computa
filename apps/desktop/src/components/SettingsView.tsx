import { useState } from "react";
import { downloadModel, setModelPath } from "@computa/shared";
import type { AppSettings } from "@computa/shared";

interface Props {
  apiKey: string | null;
  settings: AppSettings;
  onSetApiKey: (key: string) => Promise<void>;
  onUpdateSettings: (update: Partial<AppSettings>) => Promise<void>;
  onBack: () => void;
}

const MODELS = ["tiny", "base", "small", "medium"];

export function SettingsView({
  apiKey,
  settings,
  onSetApiKey,
  onUpdateSettings,
  onBack,
}: Props) {
  const [keyInput, setKeyInput] = useState(apiKey ?? "");
  const [downloading, setDownloading] = useState(false);
  const [downloadStatus, setDownloadStatus] = useState("");

  const handleSaveKey = async () => {
    await onSetApiKey(keyInput);
  };

  const handleDownloadModel = async (name: string) => {
    setDownloading(true);
    setDownloadStatus(`Downloading ${name}...`);
    try {
      const path = await downloadModel(name);
      await setModelPath(path);
      await onUpdateSettings({ modelName: name });
      setDownloadStatus(`${name} model ready.`);
    } catch (e) {
      setDownloadStatus(`Failed: ${e}`);
    } finally {
      setDownloading(false);
    }
  };

  return (
    <main className="container settings">
      <h1>Settings</h1>

      <section>
        <h2>Transcription Provider</h2>
        <div className="toggle-group">
          <button
            className={settings.provider === "cloud" ? "active" : ""}
            onClick={() => onUpdateSettings({ provider: "cloud" })}
          >
            Deepgram Cloud
          </button>
          <button
            className={settings.provider === "local" ? "active" : ""}
            onClick={() => onUpdateSettings({ provider: "local" })}
          >
            Local Whisper
          </button>
        </div>
      </section>

      {settings.provider === "cloud" && (
        <section>
          <h2>Deepgram API Key</h2>
          <div className="input-group">
            <input
              type="password"
              value={keyInput}
              onChange={(e) => setKeyInput(e.target.value)}
              placeholder="Enter your Deepgram API key"
            />
            <button onClick={handleSaveKey}>Save</button>
          </div>
        </section>
      )}

      {settings.provider === "local" && (
        <section>
          <h2>Whisper Model</h2>
          <div className="model-list">
            {MODELS.map((name) => (
              <div key={name} className="model-item">
                <span>
                  {name} {settings.modelName === name && "(active)"}
                </span>
                <button
                  onClick={() => handleDownloadModel(name)}
                  disabled={downloading}
                >
                  {settings.modelName === name ? "Re-download" : "Download"}
                </button>
              </div>
            ))}
          </div>
          {downloadStatus && <p className="download-status">{downloadStatus}</p>}
        </section>
      )}

      <section>
        <h2>Hotkey</h2>
        <p className="hotkey-display">
          ⌘⇧Space — push-to-talk (not configurable yet)
        </p>
      </section>

      <button className="back-btn" onClick={onBack}>
        Back
      </button>
    </main>
  );
}
