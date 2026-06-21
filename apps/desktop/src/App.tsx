import { useState } from "react";
import { DictationView } from "./components/DictationView";
import { SettingsView } from "./components/SettingsView";
import { useSettings } from "./hooks/useSettings";
import "./App.css";

function App() {
  const [view, setView] = useState<"dictation" | "settings">("dictation");
  const { apiKey, settings, loaded, setApiKey, updateSettings } = useSettings();

  if (!loaded) {
    return (
      <main className="container">
        <p>Loading...</p>
      </main>
    );
  }

  if (view === "settings") {
    return (
      <SettingsView
        apiKey={apiKey}
        settings={settings}
        onSetApiKey={setApiKey}
        onUpdateSettings={updateSettings}
        onBack={() => setView("dictation")}
      />
    );
  }

  return (
    <DictationView
      apiKey={apiKey}
      provider={settings.provider}
      onOpenSettings={() => setView("settings")}
    />
  );
}

export default App;
