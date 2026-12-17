import { createMemoryHistory } from "@tanstack/react-router";
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { App } from "@/app";
import { createAppRouter } from "@/router";

describe("App", () => {
  it("renders the placeholder page at /", async () => {
    const router = createAppRouter(createMemoryHistory({ initialEntries: ["/"] }));
    render(<App router={router} />);
    expect(
      await screen.findByText("The assistant that helps you navigate your life."),
    ).toBeInTheDocument();
  });
});
