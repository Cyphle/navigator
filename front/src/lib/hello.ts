import { useQuery } from "@tanstack/react-query";

export const fetchHello = async (): Promise<string> => {
  const response = await fetch("/api/hello");
  if (!response.ok) {
    throw new Error(`GET /api/hello failed with status ${response.status}`);
  }
  const body = (await response.json()) as { message: string };
  return body.message;
};

export const useHello = () => {
  return useQuery({ queryKey: ["hello"], queryFn: fetchHello });
};
