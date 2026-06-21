import { useState } from "react";
import { DictationView } from "./components/DictationView";
import "./App.css";

function App() {
  const [view, setView] = useState<"dictation" | "settings">("dictation");
  // setApiKey will be wired in Task 7 (settings UI)
  const [apiKey, setApiKey] = useState<string | null>(null);
  void setApiKey; // suppress unused-var until Task 7 wires this up

  if (view === "settings") {
    return (
      <main className="container">
        <h1>Settings</h1>
        <p>Settings UI is wired in Task 7.</p>
        <button onClick={() => setView("dictation")}>Back</button>
      </main>
    );
  }

  return (
    <DictationView
      apiKey={apiKey}
      onOpenSettings={() => setView("settings")}
    />
  );
}

export default App;
