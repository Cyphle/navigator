import { useQuery } from "@tanstack/react-query";

export const fetchHello = async (): Promise<string> => {
  const response = await fetch("/api/hello");
  if (!response.ok) {
    throw new Error(`GET /api/hello failed with status ${response.status}`);
  }
  const body: unknown = await response.json();
  const message = (body as { message?: unknown } | null)?.message;
  if (typeof message !== "string") {
    throw new Error("GET /api/hello returned a body without a string message");
  }
  return message;
};

export const useHello = () => {
  return useQuery({ queryKey: ["hello"], queryFn: fetchHello });
};
