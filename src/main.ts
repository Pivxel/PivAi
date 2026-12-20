import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type Drawing = {
  size: number;
  sprites: number[][];
  unknown: string[];
  fixed: [string, string][];
};
type Draw = { model?: string; prompt: string; size: number; sprites: number[][] };
type Project = { version: number; draws: Draw[] };

const form = document.querySelector<HTMLFormElement>("#form")!;
const input = document.querySelector<HTMLInputElement>("#prompt")!;
const button = document.querySelector<HTMLButtonElement>("#go")!;
const results = document.querySelector<HTMLElement>("#results")!;
const status = document.querySelector<HTMLElement>("#status")!;
const fresh = document.querySelector<HTMLButtonElement>("#new")!;
const list = document.querySelector<HTMLUListElement>("#projects")!;
const picker = document.querySelector<HTMLSelectElement>("#model")!;
const info = document.querySelector<HTMLElement>("#info")!;

// remember the model that was picked last
picker.value = localStorage.getItem("model") ?? "64";
if (!picker.value) picker.value = "64"; // a model that no longer exists
picker.addEventListener("change", () => localStorage.setItem("model", picker.value));
document.querySelector("#about")!.addEventListener("click", () => (info.hidden = false));
document.querySelector("#close")!.addEventListener("click", () => (info.hidden = true));

// the open project; it has no name until its first drawing is saved
let name: string | null = null;
let project: Project = { version: 1, draws: [] };
// no switching projects while a drawing is on the way
let busy = false;

function card(rgba: number[], size: number, prompt: string): HTMLElement {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  canvas.getContext("2d")!.putImageData(new ImageData(new Uint8ClampedArray(rgba), size, size), 0, 0);
  canvas.title = "Click to save";
  canvas.addEventListener("click", async () => {
    try {
      status.textContent = "Saved to " + (await invoke<string>("save", { rgba, size, prompt }));
    } catch (error) {
      status.textContent = String(error);
    }
  });
  return canvas;
}

function show(draw: Draw): HTMLElement {
  const title = document.createElement("h2");
  title.textContent = draw.prompt + (draw.size === 16 ? "  (16x16)" : "  (64x64)");
  const row = document.createElement("div");
  row.className = "row";
  row.append(...draw.sprites.map((s) => card(s, draw.size, draw.prompt)));
  results.append(title, row);
  return row;
}

function showProject() {
  results.replaceChildren();
  if (!project.draws.length) {
    const hint = document.createElement("p");
    hint.className = "hint";
    hint.textContent = 'Type something like "green frog" or "gold sword".';
    results.append(hint);
  }
  project.draws.forEach(show);
}

async function showList() {
  const names = await invoke<string[]>("projects");
  list.replaceChildren(
    ...names.map((n) => {
      const item = document.createElement("li");
      item.classList.toggle("open", n === name);

      const open = document.createElement("button");
      open.type = "button";
      open.className = "name";
      open.textContent = open.title = n;
      open.addEventListener("click", () => openProject(n));

      // two clicks, so one slip does not lose a project
      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "delete";
      remove.textContent = "x";
      remove.title = "Delete";
      remove.addEventListener("click", () => deleteProject(n, remove));
      remove.addEventListener("mouseleave", () => (remove.textContent = "x"));

      item.append(open, remove);
      return item;
    }),
  );
}

async function openProject(next: string) {
  if (busy) return;
  try {
    const opened = await invoke<Project>("open_project", { name: next });
    name = next;
    project = opened;
    showProject();
    status.textContent = "";
    await showList();
  } catch (error) {
    status.textContent = String(error);
  }
}

async function deleteProject(gone: string, remove: HTMLButtonElement) {
  if (busy) return;
  if (remove.textContent === "x") {
    remove.textContent = "delete?";
    return;
  }
  try {
    await invoke("delete_project", { name: gone });
    if (gone === name) newProject();
    await showList();
  } catch (error) {
    status.textContent = String(error);
  }
}

function newProject() {
  if (busy) return;
  name = null;
  project = { version: 1, draws: [] };
  showProject();
  status.textContent = "";
  input.focus();
}

fresh.addEventListener("click", async () => {
  newProject();
  await showList();
});

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  const prompt = input.value.trim();
  if (!prompt || busy) return;
  busy = button.disabled = fresh.disabled = picker.disabled = true;
  status.textContent = "Drawing... this can take a while on a processor.";
  try {
    const model = picker.value;
    const drawing = await invoke<Drawing>("generate", { model, prompt, count: 4 });
    const draw = { model, prompt, size: drawing.size, sprites: drawing.sprites };
    results.querySelector(".hint")?.remove();
    project.draws.push(draw);
    show(draw).scrollIntoView({ behavior: "smooth" });

    const notes = drawing.fixed.map(([typed, read]) => `Read "${typed}" as "${read}".`);
    if (drawing.unknown.length) notes.push("PivAi has not learned: " + drawing.unknown.join(", "));
    status.textContent = notes.join(" ") || "Click a sprite to save it.";

    name = await invoke<string>("save_project", { name, project });
    await showList();
  } catch (error) {
    status.textContent = String(error);
  } finally {
    busy = button.disabled = fresh.disabled = picker.disabled = false;
  }
});

const offer = document.querySelector<HTMLElement>("#offer")!;
const progress = document.querySelector<HTMLElement>("#progress")!;
const skip = document.querySelector<HTMLButtonElement>("#skip")!;
const download = document.querySelector<HTMLButtonElement>("#download")!;

skip.addEventListener("click", async () => {
  offer.hidden = true;
  await invoke("gpu_skip");
  input.focus();
});

download.addEventListener("click", async () => {
  skip.disabled = download.disabled = true;
  progress.textContent = "Downloading... 0%";
  const stop = await listen<number>("gpu-progress", (event) => {
    progress.textContent = `Downloading... ${event.payload}%`;
  });
  try {
    await invoke("gpu_download");
    offer.hidden = true;
    status.textContent = "Ready. PivAi will draw on your graphics card.";
    input.focus();
  } catch (error) {
    progress.textContent = String(error);
    skip.disabled = download.disabled = false;
  } finally {
    stop();
  }
});

invoke<boolean>("gpu_offer").then((show) => (offer.hidden = !show));

showProject();
showList().catch((error) => (status.textContent = String(error)));
