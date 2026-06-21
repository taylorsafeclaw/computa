import { useState, useEffect, useCallback } from "react";
import {
  getApiKey,
  setApiKey as saveApiKey,
  getSettings,
  setSettings as saveSettings,
  type AppSettings,
} from "@computa/shared";

export function useSettings() {
  const [apiKey, setApiKeyState] = useState<string | null>(null);
  const [settings, setSettingsState] = useState<AppSettings>({
    provider: "cloud",
    modelName: "base",
  });
  const [loaded, setLoaded] = useState(false);

  useEffect(() => {
    Promise.all([getApiKey(), getSettings()]).then(([key, s]) => {
      setApiKeyState(key);
      setSettingsState(s);
      setLoaded(true);
    });
  }, []);

  const setApiKey = useCallback(async (key: string) => {
    await saveApiKey(key);
    setApiKeyState(key || null);
  }, []);

  const updateSettings = useCallback(
    async (update: Partial<AppSettings>) => {
      const next = { ...settings, ...update } as AppSettings;
      await saveSettings(next);
      setSettingsState(next);
    },
    [settings],
  );

  return { apiKey, settings, loaded, setApiKey, updateSettings };
}
