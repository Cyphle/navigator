import { describe, expect, it } from "vitest";
import { stripApiPrefix } from "./proxy";

describe("stripApiPrefix", () => {
  it("maps /api to /", () => expect(stripApiPrefix("/api")).toBe("/"));
  it("maps /api/x to /x", () => expect(stripApiPrefix("/api/x")).toBe("/x"));
  it("keeps the query string", () => expect(stripApiPrefix("/api/x?a=1")).toBe("/x?a=1"));
  it("leaves /apifoo untouched", () => expect(stripApiPrefix("/apifoo")).toBe("/apifoo"));
});
