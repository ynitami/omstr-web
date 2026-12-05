import type { Camera } from "./camera";
import type { AffineFields, OpenedUnderlay, RectFields } from "../heavy/protocol";

export const GRAYSCALE_WEIGHTS = [0.3, 0.59, 0.11] as const;
export const GRAY_OVER_UNPAINTED = 146 / 255;

const vertexShader = `#version 300 es
precision highp float;
uniform vec4 u_nativeRect;
uniform mat2 u_linear;
uniform vec2 u_offset;
uniform vec2 u_center;
uniform float u_pxPerMm;
uniform vec2 u_viewport;
out vec2 v_texel;
void main() {
  vec2 corner = vec2(float(gl_VertexID & 1), float((gl_VertexID >> 1) & 1));
  vec2 native = vec2(mix(u_nativeRect.x, u_nativeRect.z, corner.x), mix(u_nativeRect.w, u_nativeRect.y, corner.y));
  vec2 reference = u_linear * native + u_offset;
  vec2 px = (reference - u_center) * u_pxPerMm;
  gl_Position = vec4(px * 2.0 / u_viewport, 0.0, 1.0);
  v_texel = corner;
}`;

const fragmentShader = `#version 300 es
precision highp float;
uniform sampler2D u_tile;
uniform bool u_grayscale;
uniform float u_dim;
uniform vec3 u_weights;
uniform float u_unpaintedGray;
in vec2 v_texel;
out vec4 fragColor;
void main() {
  vec4 color = texture(u_tile, v_texel);
  if (u_grayscale) {
    float gray = u_unpaintedGray * (1.0 - color.a) + dot(color.rgb, u_weights);
    color = vec4(vec3(gray), 1.0);
  }
  fragColor = vec4(u_dim) + color * (1.0 - u_dim);
}`;

export type UnderlayDisplayFields = { dimPercent: number; grayscale: boolean };

export type UnderlayPlacement = {
  toReference: AffineFields;
  display: UnderlayDisplayFields;
};

type Tile = { nativeRect: RectFields; texture: WebGLTexture; bytes: number };

export class UploadedUnderlay {
  constructor(
    readonly tiles: Tile[],
    readonly nativeBounds: RectFields,
    readonly gpuBytes: number,
  ) {}
}

export function tileNativeRect(opened: Pick<OpenedUnderlay, "nativeBounds" | "rasterWidth" | "rasterHeight">, tile: { x: number; y: number; width: number; height: number }): RectFields {
  const [minX, minY, maxX, maxY] = opened.nativeBounds;
  const mmPerPixelX = (maxX - minX) / opened.rasterWidth;
  const mmPerPixelY = (maxY - minY) / opened.rasterHeight;
  return [minX + tile.x * mmPerPixelX, maxY - (tile.y + tile.height) * mmPerPixelY, minX + (tile.x + tile.width) * mmPerPixelX, maxY - tile.y * mmPerPixelY];
}

export function textureTileLimit(gl: WebGL2RenderingContext): number {
  return Math.min(gl.getParameter(gl.MAX_TEXTURE_SIZE) as number, 4096);
}

export function dimAlpha(dimPercent: number): number {
  return Math.min(1, Math.max(0, dimPercent / 100));
}

export class UnderlayRenderer {
  private program: WebGLProgram;
  private vao: WebGLVertexArrayObject;
  private uniforms: Record<"nativeRect" | "linear" | "offset" | "center" | "pxPerMm" | "viewport" | "tile" | "grayscale" | "dim" | "weights" | "unpaintedGray", WebGLUniformLocation>;

  constructor(readonly gl: WebGL2RenderingContext) {
    this.program = link(gl, vertexShader, fragmentShader);
    this.vao = gl.createVertexArray()!;
    const at = (name: string) => gl.getUniformLocation(this.program, `u_${name}`)!;
    this.uniforms = {
      nativeRect: at("nativeRect"),
      linear: at("linear"),
      offset: at("offset"),
      center: at("center"),
      pxPerMm: at("pxPerMm"),
      viewport: at("viewport"),
      tile: at("tile"),
      grayscale: at("grayscale"),
      dim: at("dim"),
      weights: at("weights"),
      unpaintedGray: at("unpaintedGray"),
    };
  }

  upload(opened: OpenedUnderlay): UploadedUnderlay {
    const gl = this.gl;
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    let gpuBytes = 0;
    const tiles = opened.tiles.map((tile) => {
      const texture = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, texture);
      const levels = Math.floor(Math.log2(Math.max(tile.width, tile.height))) + 1;
      gl.texStorage2D(gl.TEXTURE_2D, levels, gl.RGBA8, tile.width, tile.height);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, tile.bitmap);
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      tile.bitmap.close();
      const bytes = Math.round(tile.width * tile.height * 4 * (4 / 3));
      gpuBytes += bytes;
      return { nativeRect: tileNativeRect(opened, tile), texture, bytes };
    });
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    return new UploadedUnderlay(tiles, opened.nativeBounds, gpuBytes);
  }

  release(underlay: UploadedUnderlay) {
    for (const tile of underlay.tiles) this.gl.deleteTexture(tile.texture);
  }

  draw(camera: Camera, origin: readonly [number, number], viewport: { width: number; height: number }, underlay: UploadedUnderlay, placement: UnderlayPlacement) {
    const gl = this.gl;
    const [a, b, c, d, tx, ty] = placement.toReference;
    gl.useProgram(this.program);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.uniformMatrix2fv(this.uniforms.linear, false, [a, b, c, d]);
    gl.uniform2f(this.uniforms.offset, tx - origin[0], ty - origin[1]);
    gl.uniform2f(this.uniforms.center, camera.centerX, camera.centerY);
    gl.uniform1f(this.uniforms.pxPerMm, camera.pxPerMm);
    gl.uniform2f(this.uniforms.viewport, viewport.width, viewport.height);
    gl.uniform1i(this.uniforms.grayscale, placement.display.grayscale ? 1 : 0);
    gl.uniform1f(this.uniforms.dim, dimAlpha(placement.display.dimPercent));
    gl.uniform3f(this.uniforms.weights, ...GRAYSCALE_WEIGHTS);
    gl.uniform1f(this.uniforms.unpaintedGray, GRAY_OVER_UNPAINTED);
    gl.uniform1i(this.uniforms.tile, 0);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindVertexArray(this.vao);
    for (const tile of underlay.tiles) {
      gl.bindTexture(gl.TEXTURE_2D, tile.texture);
      gl.uniform4f(this.uniforms.nativeRect, ...tile.nativeRect);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    gl.bindVertexArray(null);
    gl.bindTexture(gl.TEXTURE_2D, null);
  }
}

function compile(gl: WebGL2RenderingContext, type: number, source: string): WebGLShader {
  const shader = gl.createShader(type)!;
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? "shader");
  return shader;
}

function link(gl: WebGL2RenderingContext, vs: string, fs: string): WebGLProgram {
  const program = gl.createProgram()!;
  gl.attachShader(program, compile(gl, gl.VERTEX_SHADER, vs));
  gl.attachShader(program, compile(gl, gl.FRAGMENT_SHADER, fs));
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? "program");
  return program;
}
