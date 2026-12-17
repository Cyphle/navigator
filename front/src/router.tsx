import { createRootRoute, createRoute, createRouter, Outlet } from "@tanstack/react-router";

import { HomePage } from "@/pages/home";

const rootRoute = createRootRoute({ component: Outlet });
const indexRoute = createRoute({ getParentRoute: () => rootRoute, path: "/", component: HomePage });

export const routeTree = rootRoute.addChildren([indexRoute]);

export const createAppRouter = (history?: Parameters<typeof createRouter>[0]["history"]) => {
  return createRouter({ routeTree, history });
};

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof createAppRouter>;
  }
}
