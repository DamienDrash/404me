import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";

// Browser preview with fictional data (`npm run preview:mock`); the mock is
// tree-shaken out of every other build because MODE is a build-time constant.
if (import.meta.env.MODE === "mock") {
  const { installMock } = await import("./mock/ipc");
  installMock();
}

const app = mount(App, { target: document.getElementById("app")! });

export default app;
