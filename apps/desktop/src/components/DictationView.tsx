import { useRecording } from "../hooks/useRecording";
import { useDeepgram } from "../hooks/useDeepgram";

interface Props {
  apiKey: string | null;
  provider: "cloud" | "local";
  onOpenSettings: () => void;
}

export function DictationView({ apiKey, provider, onOpenSettings }: Props) {
  const { isRecording, sampleRate, onAudioData } = useRecording(provider);
  const { interim } = useDeepgram(
    provider === "cloud"
      ? { apiKey, sampleRate, isRecording, onAudioData }
      : { apiKey: null, sampleRate: null, isRecording: false, onAudioData },
  );

  const idleLabel =
    provider === "cloud"
      ? "Press ⌘⇧Space to dictate (cloud)"
      : "Press ⌘⇧Space to dictate (local)";

  return (
    <main className="container">
      <h1>Computa</h1>
      <div className={`status-indicator ${isRecording ? "recording" : ""}`}>
        {isRecording ? "Recording..." : idleLabel}
      </div>
      {provider === "cloud" && interim && (
        <p className="interim-text">{interim}</p>
      )}
      {provider === "cloud" && !apiKey && (
        <p className="warning">
          No API key configured.{" "}
          <button onClick={onOpenSettings}>Open Settings</button>
        </p>
      )}
      <button className="settings-btn" onClick={onOpenSettings}>
        Settings
      </button>
    </main>
  );
}
