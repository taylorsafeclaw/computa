import { buildDeepgramUrl, type DeepgramStreamOptions } from "./url";

export interface TranscriptEvent {
  text: string;
  isFinal: boolean;
}

export class DeepgramStream {
  private ws: WebSocket | null = null;

  constructor(private options: DeepgramStreamOptions) {}

  connect(onTranscript: (event: TranscriptEvent) => void): void {
    const url = buildDeepgramUrl(this.options);
    this.ws = new WebSocket(url);

    this.ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        const alt = data.channel?.alternatives?.[0];
        if (alt?.transcript) {
          onTranscript({
            text: alt.transcript,
            isFinal: data.is_final ?? false,
          });
        }
      } catch {
        // ignore non-JSON messages (e.g. metadata)
      }
    };
  }

  send(pcmData: ArrayBuffer | Uint8Array): void {
    if (this.ws?.readyState === WebSocket.OPEN) {
      this.ws.send(pcmData);
    }
  }

  close(): void {
    if (this.ws) {
      if (this.ws.readyState === WebSocket.OPEN) {
        this.ws.send(JSON.stringify({ type: "CloseStream" }));
      }
      this.ws.close();
      this.ws = null;
    }
  }
}
