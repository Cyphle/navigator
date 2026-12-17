import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { useHello } from "@/lib/hello";

export const HomePage = () => {
  const hello = useHello();

  return (
    <main className="flex min-h-screen items-center justify-center p-6">
      <Card className="w-full max-w-md">
        <CardHeader>
          <CardTitle>Navigator</CardTitle>
          <CardDescription>The assistant that helps you navigate your life.</CardDescription>
        </CardHeader>
        <CardContent>
          {hello.isPending && <p>Loading…</p>}
          {hello.isError && <p role="alert">Could not load the greeting.</p>}
          {hello.isSuccess && <p>{hello.data}</p>}
        </CardContent>
      </Card>
    </main>
  );
};
