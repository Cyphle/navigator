import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";

import { createAppRouter } from "@/router";

const queryClient = new QueryClient();
const defaultRouter = createAppRouter();

export const App = ({
  router = defaultRouter,
}: {
  router?: ReturnType<typeof createAppRouter>;
}) => {
  return (
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>
  );
};
