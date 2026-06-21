import { useRecording } from "../hooks/useRecording";
import { useDeepgram } from "../hooks/useDeepgram";

interface Props {
  apiKey: string | null;
  onOpenSettings: () => void;
}

export function DictationView({ apiKey, onOpenSettings }: Props) {
  const { isRecording, sampleRate, onAudioData } = useRecording();
  const { interim } = useDeepgram({
    apiKey,
    sampleRate,
    isRecording,
    onAudioData,
  });

  return (
    <main className="container">
      <h1>Computa</h1>
      <div className={`status-indicator ${isRecording ? "recording" : ""}`}>
        {isRecording ? "Recording..." : "Press ⌘⇧Space to dictate"}
      </div>
      {interim && <p className="interim-text">{interim}</p>}
      {!apiKey && (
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
