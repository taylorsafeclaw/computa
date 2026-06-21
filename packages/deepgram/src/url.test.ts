import { describe, it, expect } from "vitest";
import { buildDeepgramUrl } from "./url";

describe("buildDeepgramUrl", () => {
  it("includes default params and api key", () => {
    const url = buildDeepgramUrl({ apiKey: "test-key", sampleRate: 16000 });
    expect(url).toContain("wss://api.deepgram.com/v1/listen?");
    expect(url).toContain("encoding=linear16");
    expect(url).toContain("sample_rate=16000");
    expect(url).toContain("channels=1");
    expect(url).toContain("model=nova-2");
    expect(url).toContain("interim_results=true");
    expect(url).toContain("token=test-key");
  });

  it("includes language when provided", () => {
    const url = buildDeepgramUrl({
      apiKey: "test-key",
      sampleRate: 16000,
      language: "es",
    });
    expect(url).toContain("language=es");
  });
});
