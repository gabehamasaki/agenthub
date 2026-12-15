import "@fontsource-variable/atkinson-hyperlegible-next";
import "@fontsource-variable/pixelify-sans";
import "./styles.css";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { ContextMenu } from "../components/context-menu";
import { startClickSounds } from "../lib/sounds";
import { App } from "./app";
import { TitleBar } from "./title-bar";
import { startTheme } from "./theme";

// Commands are local and deterministic: retrying or going "offline" only hides errors.
const queryClient = new QueryClient({
  defaultOptions: {
    queries: { retry: false, networkMode: "always" },
    mutations: { networkMode: "always" },
  },
});

const root = document.getElementById("root");
if (!root) throw new Error("Missing #root element");

startTheme();
startClickSounds();

createRoot(root).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <TitleBar />
      <App />
      <ContextMenu />
    </QueryClientProvider>
  </StrictMode>,
);
