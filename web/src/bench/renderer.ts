import type { Camera, Extent } from "./camera";

const shapeVertexShader = `#version 300 es
layout(location = 0) in vec2 a_position;
uniform vec2 u_center;
uniform float u_pxPerMm;
uniform vec2 u_viewport;
void main() {
  vec2 px = (a_position - u_center) * u_pxPerMm;
  gl_Position = vec4(px * 2.0 / u_viewport, 0.0, 1.0);
}`;

const shapeFragmentShader = `#version 300 es
precision mediump float;
uniform vec4 u_color;
out vec4 fragColor;
void main() {
  fragColor = vec4(u_color.rgb * u_color.a, u_color.a);
}`;

const compositeVertexShader = `#version 300 es
void main() {
  vec2 corner = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}`;

const compositeFragmentShader = `#version 300 es
precision mediump float;
uniform sampler2D u_layer;
uniform float u_opacity;
out vec4 fragColor;
void main() {
  fragColor = texelFetch(u_layer, ivec2(gl_FragCoord.xy), 0) * u_opacity;
}`;

type Chunk = { first: number; count: number; bounds: Extent; opacity: number };
type Layer = { rgb: [number, number, number]; opacity: number; chunks: Chunk[] };

export type MeshUpload = {
  vertices: Float32Array;
  floatsPerVertex: number;
  ranges: Uint32Array;
  colors: Float32Array;
  layerChunks: Uint32Array;
  chunkRanges: Uint32Array;
  chunkBounds: Float32Array;
  chunkOpacities: Float32Array;
};

export type LayerRange = readonly [start: number, end: number];

export type DrawOptions = {
  target?: RenderTarget;
  layers?: readonly LayerRange[];
  clear?: boolean;
  visible?: Extent;
};

export type DrawResult = { drawnChunks: number; skippedChunks: number };

const MSAA_SAMPLE_LIMIT = 4;

type Surface = { framebuffer: WebGLFramebuffer; renderbuffer: WebGLRenderbuffer };

function multisampled(gl: WebGL2RenderingContext, width: number, height: number): Surface {
  const renderbuffer = gl.createRenderbuffer()!;
  gl.bindRenderbuffer(gl.RENDERBUFFER, renderbuffer);
  const samples = Math.min(MSAA_SAMPLE_LIMIT, gl.getParameter(gl.MAX_SAMPLES) as number);
  gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.RGBA8, width, height);
  const framebuffer = gl.createFramebuffer()!;
  gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
  gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, renderbuffer);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  return { framebuffer, renderbuffer };
}

function deleteSurface(gl: WebGL2RenderingContext, surface: Surface) {
  gl.deleteFramebuffer(surface.framebuffer);
  gl.deleteRenderbuffer(surface.renderbuffer);
}

export class RenderTarget {
  readonly samples: Surface;
  private readonly resolved: Surface;

  constructor(
    private readonly gl: WebGL2RenderingContext,
    readonly width: number,
    readonly height: number,
  ) {
    this.samples = multisampled(gl, width, height);
    const renderbuffer = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, renderbuffer);
    gl.renderbufferStorage(gl.RENDERBUFFER, gl.RGBA8, width, height);
    const framebuffer = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, renderbuffer);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.resolved = { framebuffer, renderbuffer };
  }

  readTopDown(): Uint8Array {
    const { gl, width, height } = this;
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.samples.framebuffer);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.resolved.framebuffer);
    gl.blitFramebuffer(0, 0, width, height, 0, 0, width, height, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.resolved.framebuffer);
    const bottomUp = new Uint8Array(width * height * 4);
    gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, bottomUp);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
    const rowBytes = width * 4;
    const topDown = new Uint8Array(bottomUp.length);
    for (let row = 0; row < height; row++) {
      topDown.set(bottomUp.subarray((height - 1 - row) * rowBytes, (height - row) * rowBytes), row * rowBytes);
    }
    return topDown;
  }

  dispose() {
    deleteSurface(this.gl, this.samples);
    deleteSurface(this.gl, this.resolved);
  }
}

class LayerBuffer {
  readonly samples: Surface;
  readonly framebuffer: WebGLFramebuffer;
  readonly texture: WebGLTexture;

  constructor(
    private readonly gl: WebGL2RenderingContext,
    readonly width: number,
    readonly height: number,
  ) {
    this.samples = multisampled(gl, width, height);
    this.texture = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, width, height);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.bindTexture(gl.TEXTURE_2D, null);
    this.framebuffer = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.framebuffer);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.texture, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  resolve() {
    const { gl, width, height } = this;
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.samples.framebuffer);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.framebuffer);
    gl.blitFramebuffer(0, 0, width, height, 0, 0, width, height, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
  }

  dispose() {
    deleteSurface(this.gl, this.samples);
    this.gl.deleteFramebuffer(this.framebuffer);
    this.gl.deleteTexture(this.texture);
  }
}

function intersects(a: Extent, b: Extent) {
  return a.minX <= b.maxX && b.minX <= a.maxX && a.minY <= b.maxY && b.minY <= a.maxY;
}

export function cameraExtent(camera: Camera): Extent {
  const halfWidth = camera.widthPx / 2 / camera.pxPerMm;
  const halfHeight = camera.heightPx / 2 / camera.pxPerMm;
  return {
    minX: camera.centerX - halfWidth,
    minY: camera.centerY - halfHeight,
    maxX: camera.centerX + halfWidth,
    maxY: camera.centerY + halfHeight,
  };
}

export class MapRenderer {
  readonly gl: WebGL2RenderingContext;
  private shapeProgram: WebGLProgram;
  private compositeProgram: WebGLProgram;
  private vao: WebGLVertexArrayObject;
  private emptyVao: WebGLVertexArrayObject;
  private buffer: WebGLBuffer | null = null;
  private layers: Layer[] = [];
  private layerBuffer: LayerBuffer | null = null;
  private uniforms: Record<"center" | "pxPerMm" | "viewport" | "color", WebGLUniformLocation>;
  private compositeUniforms: Record<"layer" | "opacity", WebGLUniformLocation>;
  gpuBytes = 0;

  constructor(canvas: HTMLCanvasElement) {
    const gl = canvas.getContext("webgl2", { antialias: true, alpha: false, powerPreference: "high-performance" });
    if (!gl) throw new Error("WebGL2 が使えません");
    this.gl = gl;
    this.shapeProgram = link(gl, shapeVertexShader, shapeFragmentShader);
    this.compositeProgram = link(gl, compositeVertexShader, compositeFragmentShader);
    this.vao = gl.createVertexArray()!;
    this.emptyVao = gl.createVertexArray()!;
    const at = (program: WebGLProgram, name: string) => gl.getUniformLocation(program, name)!;
    this.uniforms = {
      center: at(this.shapeProgram, "u_center"),
      pxPerMm: at(this.shapeProgram, "u_pxPerMm"),
      viewport: at(this.shapeProgram, "u_viewport"),
      color: at(this.shapeProgram, "u_color"),
    };
    this.compositeUniforms = { layer: at(this.compositeProgram, "u_layer"), opacity: at(this.compositeProgram, "u_opacity") };
  }

  get layerCount() {
    return this.layers.length;
  }

  createTarget(width: number, height: number) {
    return new RenderTarget(this.gl, width, height);
  }

  upload(mesh: MeshUpload) {
    const gl = this.gl;
    this.release();
    this.buffer = gl.createBuffer()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, mesh.vertices, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, mesh.floatsPerVertex * 4, 0);
    gl.bindVertexArray(null);
    this.gpuBytes = mesh.vertices.byteLength;
    this.layers = [];
    for (let i = 0; i < mesh.ranges.length / 2; i++) {
      const c = mesh.colors.subarray(i * 4, i * 4 + 4);
      const firstChunk = mesh.layerChunks[i * 2];
      const chunks: Chunk[] = [];
      for (let k = firstChunk; k < firstChunk + mesh.layerChunks[i * 2 + 1]; k++) {
        const b = mesh.chunkBounds.subarray(k * 4, k * 4 + 4);
        chunks.push({
          first: mesh.chunkRanges[k * 2],
          count: mesh.chunkRanges[k * 2 + 1],
          bounds: { minX: b[0], minY: b[1], maxX: b[2], maxY: b[3] },
          opacity: mesh.chunkOpacities[k],
        });
      }
      this.layers.push({ rgb: [c[0], c[1], c[2]], opacity: c[3], chunks });
    }
  }

  release() {
    if (this.buffer) this.gl.deleteBuffer(this.buffer);
    this.buffer = null;
    this.gpuBytes = 0;
    this.layers = [];
    this.layerBuffer?.dispose();
    this.layerBuffer = null;
  }

  draw(camera: Camera, options: DrawOptions = {}): DrawResult {
    const gl = this.gl;
    const result: DrawResult = { drawnChunks: 0, skippedChunks: 0 };
    const target = options.target ?? null;
    const width = target?.width ?? camera.widthPx;
    const height = target?.height ?? camera.heightPx;
    const destination = target?.samples.framebuffer ?? null;
    gl.bindFramebuffer(gl.FRAMEBUFFER, destination);
    gl.viewport(0, 0, width, height);
    if (options.clear ?? true) {
      gl.clearColor(1, 1, 1, 1);
      gl.clear(gl.COLOR_BUFFER_BIT);
    }
    if (!this.buffer) return result;
    const visible = options.visible ?? cameraExtent(camera);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    for (const [start, end] of options.layers ?? [[0, this.layers.length]]) {
      for (let position = Math.min(end, this.layers.length) - 1; position >= Math.max(start, 0); position--) {
        const layer = this.layers[position];
        if (!(layer.opacity > 0)) continue;
        const chunks = layer.chunks.filter((chunk) => intersects(chunk.bounds, visible));
        result.skippedChunks += layer.chunks.length - chunks.length;
        result.drawnChunks += chunks.length;
        if (chunks.length === 0) continue;
        if (layer.opacity >= 1) {
          this.drawChunks(camera, width, height, layer, chunks);
          continue;
        }
        const buffer = this.layerBufferOf(width, height);
        gl.bindFramebuffer(gl.FRAMEBUFFER, buffer.samples.framebuffer);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        this.drawChunks(camera, width, height, layer, chunks);
        buffer.resolve();
        gl.bindFramebuffer(gl.FRAMEBUFFER, destination);
        this.composite(buffer, layer.opacity);
      }
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return result;
  }

  waitForGpu() {
    const pixel = new Uint8Array(4);
    this.gl.bindFramebuffer(this.gl.READ_FRAMEBUFFER, null);
    this.gl.readPixels(0, 0, 1, 1, this.gl.RGBA, this.gl.UNSIGNED_BYTE, pixel);
  }

  private layerBufferOf(width: number, height: number) {
    if (this.layerBuffer && this.layerBuffer.width === width && this.layerBuffer.height === height) return this.layerBuffer;
    this.layerBuffer?.dispose();
    this.layerBuffer = new LayerBuffer(this.gl, width, height);
    return this.layerBuffer;
  }

  private drawChunks(camera: Camera, width: number, height: number, layer: Layer, chunks: Chunk[]) {
    const gl = this.gl;
    gl.useProgram(this.shapeProgram);
    gl.uniform2f(this.uniforms.center, camera.centerX, camera.centerY);
    gl.uniform1f(this.uniforms.pxPerMm, camera.pxPerMm);
    gl.uniform2f(this.uniforms.viewport, width, height);
    gl.bindVertexArray(this.vao);
    for (const chunk of chunks) {
      gl.uniform4f(this.uniforms.color, layer.rgb[0], layer.rgb[1], layer.rgb[2], chunk.opacity);
      gl.drawArrays(gl.TRIANGLES, chunk.first, chunk.count);
    }
    gl.bindVertexArray(null);
  }

  private composite(buffer: LayerBuffer, opacity: number) {
    const gl = this.gl;
    gl.useProgram(this.compositeProgram);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, buffer.texture);
    gl.uniform1i(this.compositeUniforms.layer, 0);
    gl.uniform1f(this.compositeUniforms.opacity, opacity);
    gl.bindVertexArray(this.emptyVao);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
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
