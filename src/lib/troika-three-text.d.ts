declare module "troika-three-text" {
  import type * as THREE from "three";

  export class Text extends THREE.Mesh {
    text: string;
    font: string | null;
    fontSize: number;
    maxWidth: number;
    lineHeight: number;
    letterSpacing: number;
    textAlign: "left" | "right" | "center" | "justify";
    anchorX: number | "left" | "center" | "right";
    anchorY: number | "top" | "top-baseline" | "middle" | "bottom-baseline" | "bottom";
    color: number | string;
    fillOpacity: number;
    outlineWidth: number | string;
    outlineColor: number | string;
    outlineBlur: number | string;
    outlineOpacity: number;
    strokeWidth: number | string;
    strokeColor: number | string;
    strokeOpacity: number;
    depthOffset: number;
    renderOrder: number;
    material: THREE.Material;
    sync(callback?: (err?: Error) => void): void;
    dispose(): void;
  }

  export function configureTextBuilder(config: {
    defaultFontURL?: string | null;
    unicodeFontsURL?: string | null;
    sdfGlyphSize?: number;
    sdfMargin?: number;
    sdfExponent?: number;
    textureWidth?: number;
    useWorker?: boolean;
  }): void;

  export function createTextDerivedMaterial(baseMaterial: THREE.Material): THREE.ShaderMaterial;
}
