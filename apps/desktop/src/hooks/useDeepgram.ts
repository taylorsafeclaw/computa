import { useState, useRef, useEffect } from "react";
import { DeepgramStream, type TranscriptEvent } from "@computa/deepgram";
import { injectText } from "@computa/shared";

interface UseDeepgramOptions {
  apiKey: string | null;
  sampleRate: number | null;
  isRecording: boolean;
  onAudioData: (cb: (data: Uint8Array) => void) => void;
}

export function useDeepgram({
  apiKey,
  sampleRate,
  isRecording,
  onAudioData,
}: UseDeepgramOptions) {
  const [interim, setInterim] = useState("");
  const streamRef = useRef<DeepgramStream | null>(null);
  const finalTextRef = useRef("");

  useEffect(() => {
    if (!isRecording || !apiKey || !sampleRate) {
      return;
    }

    finalTextRef.current = "";
    setInterim("");

    const stream = new DeepgramStream({ apiKey, sampleRate });
    streamRef.current = stream;

    stream.connect((event: TranscriptEvent) => {
      if (event.isFinal) {
        finalTextRef.current += event.text + " ";
        setInterim("");
      } else {
        setInterim(event.text);
      }
    });

    onAudioData((data: Uint8Array) => {
      stream.send(data);
    });

    return () => {
      stream.close();
      streamRef.current = null;
      const text = finalTextRef.current.trim();
      if (text) {
        injectText(text);
      }
    };
  }, [isRecording, apiKey, sampleRate, onAudioData]);

  return { interim, final: finalTextRef.current };
}
