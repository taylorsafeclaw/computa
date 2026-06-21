import { useState, useEffect, useCallback, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import { Channel } from "@tauri-apps/api/core";
import { Events, startRecording, stopRecording } from "@computa/shared";

export function useRecording() {
  const [isRecording, setIsRecording] = useState(false);
  const [sampleRate, setSampleRate] = useState<number | null>(null);
  const audioCallbackRef = useRef<((data: Uint8Array) => void) | null>(null);

  const onAudioData = useCallback((cb: (data: Uint8Array) => void) => {
    audioCallbackRef.current = cb;
  }, []);

  const start = useCallback(async () => {
    const channel = new Channel<Uint8Array>();
    channel.onmessage = (data) => {
      audioCallbackRef.current?.(data);
    };
    const rate = await startRecording(channel);
    setSampleRate(rate);
    setIsRecording(true);
  }, []);

  const stop = useCallback(async () => {
    await stopRecording();
    setIsRecording(false);
    setSampleRate(null);
  }, []);

  useEffect(() => {
    const unlisten = listen(Events.hotkeyToggle, () => {
      if (isRecording) {
        stop();
      } else {
        start();
      }
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, [isRecording, start, stop]);

  return { isRecording, sampleRate, onAudioData, start, stop };
}
