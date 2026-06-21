import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { DeepgramStream } from "./stream";

class MockWebSocket {
  static OPEN = 1;
  static instances: MockWebSocket[] = [];
  readyState = 1; // OPEN
  onmessage: ((event: { data: string }) => void) | null = null;
  sentData: (string | ArrayBuffer | Uint8Array)[] = [];

  constructor(public url: string) {
    MockWebSocket.instances.push(this);
  }

  send(data: string | ArrayBuffer | Uint8Array) {
    this.sentData.push(data);
  }

  close() {
    this.readyState = 3; // CLOSED
  }

  simulateMessage(data: unknown) {
    this.onmessage?.({ data: JSON.stringify(data) });
  }
}

beforeEach(() => {
  MockWebSocket.instances = [];
  vi.stubGlobal("WebSocket", MockWebSocket);
});

afterEach(() => {
  vi.restoreAllMocks();
});

describe("DeepgramStream", () => {
  it("connects and receives final transcript", () => {
    const stream = new DeepgramStream({
      apiKey: "test-key",
      sampleRate: 16000,
    });
    const transcripts: { text: string; isFinal: boolean }[] = [];
    stream.connect((event) => transcripts.push(event));

    const ws = MockWebSocket.instances[0];
    ws.simulateMessage({
      channel: { alternatives: [{ transcript: "hello world" }] },
      is_final: true,
    });

    expect(transcripts).toEqual([{ text: "hello world", isFinal: true }]);
  });

  it("sends binary PCM data", () => {
    const stream = new DeepgramStream({
      apiKey: "test-key",
      sampleRate: 16000,
    });
    stream.connect(() => {});

    const pcm = new Uint8Array([1, 2, 3, 4]);
    stream.send(pcm);

    const ws = MockWebSocket.instances[0];
    expect(ws.sentData[0]).toBe(pcm);
  });

  it("sends CloseStream on close", () => {
    const stream = new DeepgramStream({
      apiKey: "test-key",
      sampleRate: 16000,
    });
    stream.connect(() => {});
    stream.close();

    const ws = MockWebSocket.instances[0];
    expect(ws.sentData).toContainEqual(
      JSON.stringify({ type: "CloseStream" }),
    );
  });
});
