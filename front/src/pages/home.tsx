import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

export const HomePage = () => {
  return (
    <main className="flex min-h-screen items-center justify-center p-6">
      <Card className="w-full max-w-md">
        <CardHeader>
          <CardTitle>Navigator</CardTitle>
          <CardDescription>The assistant that helps you navigate your life.</CardDescription>
        </CardHeader>
        <CardContent>Coming soon.</CardContent>
      </Card>
    </main>
  );
};
