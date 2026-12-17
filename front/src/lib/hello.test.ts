import { afterEach, describe, expect, it, vi } from "vitest";
import { fetchHello } from "./hello";

describe("fetchHello", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("rejects a body without a string message", async () => {
    const json = async () => {
      return { message: 42 };
    };
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue({ ok: true, json }));

    await expect(fetchHello()).rejects.toThrow("without a string message");
  });
});
