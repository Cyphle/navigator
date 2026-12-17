import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { HomePage } from "@/pages/home";

const renderPage = () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <HomePage />
    </QueryClientProvider>,
  );
};

describe("HomePage", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("shows the message returned by /api/hello", async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValue(
        new Response(JSON.stringify({ message: "Hello from Navigator" }), { status: 200 }),
      );
    vi.stubGlobal("fetch", fetchMock);

    renderPage();

    expect(await screen.findByText("Hello from Navigator")).toBeInTheDocument();
    expect(fetchMock).toHaveBeenCalledWith("/api/hello");
  });

  it("shows a loading state while the request is pending", () => {
    vi.stubGlobal("fetch", vi.fn().mockReturnValue(new Promise(() => {})));

    renderPage();

    expect(screen.getByText("Loading…")).toBeInTheDocument();
  });

  it("shows an error when the request fails", async () => {
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response("boom", { status: 502 })));

    renderPage();

    expect(await screen.findByRole("alert")).toHaveTextContent("Could not load the greeting.");
  });
});
