import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect } from "@playwright/test";
import { halveTheWindowSizesDdcd252Saves } from "./canvasScenes.ts";
import { importProject, mapState, openInEditor } from "./mapPage.ts";
import { launchProjects } from "./projects.ts";
import { coursePdf } from "./coursePdf.ts";
import { sheetPdf } from "./sheetPdf.ts";

export type SceneEvent = { name: string; courses: SceneCourse[]; sheets: { name: string }[]; underlays: { id: string; relativePath: string }[]; controls: SceneControl[]; mapScale: number };
export type SceneArea = { minX: number; minY: number; maxX: number; maxY: number };
export type SceneCourse = Record<string, unknown> & { id: string; name: string; omitsNorthLines?: boolean; elements: Record<string, unknown>[]; printArea?: SceneArea; printScale?: number; descriptionPlacement?: { topLeft: { x: number; y: number }; cellSize: number } };
export type SceneControl = Record<string, unknown> & { id: string; code: string; position: { x: number; y: number } };
export type Scene = { project: Record<string, unknown> & { event: SceneEvent }; maps: Record<string, Uint8Array> };

export function sceneProject(scene: string, replaceMap: (bytes: Uint8Array) => Uint8Array = (bytes) => bytes, edit: (event: SceneEvent) => void = () => {}): Scene {
  return projectIn(resolve(sheetPdf, scene), replaceMap, edit);
}

export function coursePdfSceneProject(scene: string, edit: (event: SceneEvent) => void = () => {}): Scene {
  return projectIn(resolve(coursePdf, scene), (bytes) => bytes, edit);
}

function projectIn(folder: string, replaceMap: (bytes: Uint8Array) => Uint8Array, edit: (event: SceneEvent) => void): Scene {
  const project = JSON.parse(halveTheWindowSizesDdcd252Saves(readFileSync(resolve(folder, "project.json"))).toString("utf8")) as Scene["project"];
  edit(project.event);
  const maps = Object.fromEntries(project.event.underlays.map((underlay) => [underlay.id, replaceMap(new Uint8Array(readFileSync(resolve(folder, underlay.relativePath))))]));
  return { project, maps };
}

export async function openScene(playwright: Parameters<typeof launchProjects>[0], browserName: string, label: string, scene: Scene, screen: { deviceScaleFactor?: number } = {}) {
  const window = await launchProjects(playwright, browserName, label, screen);
  await importProject(window.page, label, scene.project, scene.maps);
  const pane = await openInEditor(window.page, 0);
  await expect.poll(async () => (await mapState(pane)).underlays.every((underlay: { status: { kind: string } }) => underlay.status.kind === "loaded")).toBe(true);
  return { window, pane };
}
