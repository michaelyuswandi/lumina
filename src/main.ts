import { mount } from "svelte";
import "./styles/tokens.css";
import "./styles/app.css";
import App from "./App.svelte";

const target = document.getElementById("app");
if (!target) {
  throw new Error("Root #app element not found");
}

mount(App, { target });
document.getElementById("boot-preload")?.remove();
