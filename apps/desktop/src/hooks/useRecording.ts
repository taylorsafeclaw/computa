import { useState, useEffect, useCallback, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import { Channel } from "@tauri-apps/api/core";
import {
  Events,
  startRecording,
  stopRecording,
  startLocalRecording,
  stopLocalRecording,
} from "@computa/shared";

export function useRecording(provider: "cloud" | "local" = "cloud") {
  const [isRecording, setIsRecording] = useState(false);
  const [sampleRate, setSampleRate] = useState<number | null>(null);
  const audioCallbackRef = useRef<((data: Uint8Array) => void) | null>(null);

  const onAudioData = useCallback((cb: (data: Uint8Array) => void) => {
    audioCallbackRef.current = cb;
  }, []);

  const start = useCallback(async () => {
    try {
      if (provider === "local") {
        await startLocalRecording();
        setIsRecording(true);
      } else {
        const channel = new Channel<Uint8Array>();
        channel.onmessage = (data) => {
          audioCallbackRef.current?.(data);
        };
        const rate = await startRecording(channel);
        setSampleRate(rate);
        setIsRecording(true);
      }
    } catch (e) {
      console.error("Failed to start recording:", e);
    }
  }, [provider]);

  const stop = useCallback(async () => {
    try {
      if (provider === "local") {
        await stopLocalRecording();
        setIsRecording(false);
      } else {
        await stopRecording();
        setIsRecording(false);
        setSampleRate(null);
      }
    } catch (e) {
      console.error("Failed to stop recording:", e);
    }
  }, [provider]);

  useEffect(() => {
    const unlisten = listen(Events.hotkeyToggle, () => {
      if (isRecording) {
        stop().catch((e) => console.error("Failed to stop:", e));
      } else {
        start().catch((e) => console.error("Failed to start:", e));
      }
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, [isRecording, start, stop]);

  return { isRecording, sampleRate, onAudioData, start, stop };
}
