import type { Camera } from "./camera";

const vertexShader = `#version 300 es
layout(location = 0) in vec2 a_position;
layout(location = 1) in vec2 a_extrude;
uniform vec2 u_center;
uniform float u_pxPerMm;
uniform vec2 u_viewport;
void main() {
  float halfWidth = length(a_extrude);
  float minHalfWidth = 0.5 / u_pxPerMm;
  vec2 extrude = halfWidth > 0.0 ? a_extrude * max(1.0, minHalfWidth / halfWidth) : vec2(0.0);
  vec2 px = (a_position + extrude - u_center) * u_pxPerMm;
  gl_Position = vec4(px * 2.0 / u_viewport, 0.0, 1.0);
}`;

const fragmentShader = `#version 300 es
precision mediump float;
uniform vec4 u_color;
out vec4 fragColor;
void main() {
  fragColor = vec4(u_color.rgb * u_color.a, u_color.a);
}`;

type Layer = { first: number; count: number; color: [number, number, number, number] };

export type MeshUpload = {
  vertices: Float32Array;
  floatsPerVertex: number;
  ranges: Uint32Array;
  colors: Float32Array;
};

export class MapRenderer {
  readonly gl: WebGL2RenderingContext;
  private program: WebGLProgram;
  private vao: WebGLVertexArrayObject;
  private buffer: WebGLBuffer | null = null;
  private layers: Layer[] = [];
  private uniforms: Record<"center" | "pxPerMm" | "viewport" | "color", WebGLUniformLocation>;
  gpuBytes = 0;

  constructor(canvas: HTMLCanvasElement) {
    const gl = canvas.getContext("webgl2", { antialias: true, alpha: false, powerPreference: "high-performance" });
    if (!gl) throw new Error("WebGL2 が使えません");
    this.gl = gl;
    this.program = link(gl, vertexShader, fragmentShader);
    this.vao = gl.createVertexArray()!;
    const at = (name: string) => gl.getUniformLocation(this.program, name)!;
    this.uniforms = { center: at("u_center"), pxPerMm: at("u_pxPerMm"), viewport: at("u_viewport"), color: at("u_color") };
  }

  upload(mesh: MeshUpload) {
    const gl = this.gl;
    this.release();
    this.buffer = gl.createBuffer()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, mesh.vertices, gl.STATIC_DRAW);
    const stride = mesh.floatsPerVertex * 4;
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, stride, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 2, gl.FLOAT, false, stride, 8);
    gl.bindVertexArray(null);
    this.gpuBytes = mesh.vertices.byteLength;
    this.layers = [];
    for (let i = 0; i < mesh.ranges.length / 2; i++) {
      const c = mesh.colors.subarray(i * 4, i * 4 + 4);
      this.layers.push({ first: mesh.ranges[i * 2], count: mesh.ranges[i * 2 + 1], color: [c[0], c[1], c[2], c[3]] });
    }
  }

  release() {
    if (this.buffer) this.gl.deleteBuffer(this.buffer);
    this.buffer = null;
    this.gpuBytes = 0;
    this.layers = [];
  }

  draw(camera: Camera) {
    const gl = this.gl;
    gl.viewport(0, 0, camera.widthPx, camera.heightPx);
    gl.clearColor(1, 1, 1, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (!this.buffer) return;
    gl.useProgram(this.program);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.uniform2f(this.uniforms.center, camera.centerX, camera.centerY);
    gl.uniform1f(this.uniforms.pxPerMm, camera.pxPerMm);
    gl.uniform2f(this.uniforms.viewport, camera.widthPx, camera.heightPx);
    gl.bindVertexArray(this.vao);
    for (const layer of this.layers) {
      gl.uniform4fv(this.uniforms.color, layer.color);
      gl.drawArrays(gl.TRIANGLES, layer.first, layer.count);
    }
    gl.bindVertexArray(null);
  }

  waitForGpu() {
    const pixel = new Uint8Array(4);
    this.gl.readPixels(0, 0, 1, 1, this.gl.RGBA, this.gl.UNSIGNED_BYTE, pixel);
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
