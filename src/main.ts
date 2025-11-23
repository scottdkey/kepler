import "./styles.css";
import App from "./App.svelte";

// Svelte 5 with compatibility mode - using Svelte 4 API
const app = new App({
  target: document.getElementById("app")!,
});

export default app;
