export type LayerBlend = "normal" | "multiply";
export type LayerWhitening = "none" | "dimmedInWhite" | "onlyInWhite" | "outsideWhite";

export type FrameView = {
  centre: { x: number; y: number };
  pixelsPerMm: number;
  width: number;
  height: number;
};

export type CompositeLayer = {
  id: string;
  opacity: number;
  blend: LayerBlend;
  whitening: LayerWhitening;
  clip?: LayerClip;
  paint(painter: LayerPainter): void;
};

export type LayerClip = { key: string; triangles(): Float32Array };

export type MeshBand = { buffer: WebGLBuffer; layers: { rgb: [number, number, number]; chunks: { first: number; count: number; opacity: number }[] }[]; origin: [number, number] };
export type MarkBatch = { buffer: WebGLBuffer; ranges: Uint32Array; colors: Float32Array; multiplies: Uint8Array };

export type WhiteRedraw = "none" | "full" | "partial";
export type FrameStats = { layersDrawn: number; layersSkipped: number; drawn: string[]; whiteRedraw: WhiteRedraw; whitePixels: number; clipsPainted: number };

export type WhiteSource = {
  opacity: number;
  generation: number;
  change: { since: number; bounds: [number, number, number, number] | null } | null;
  triangles(): Float32Array;
};

export const WHITE_BLEED_PIXELS = 2;

const shapeVertexShader = `#version 300 es
layout(location = 0) in vec2 a_position;
uniform vec2 u_origin;
uniform vec2 u_centre;
uniform float u_pixelsPerMm;
uniform vec2 u_viewport;
void main() {
  vec2 px = (a_position + u_origin - u_centre) * u_pixelsPerMm;
  gl_Position = vec4(px * 2.0 / u_viewport, 0.0, 1.0);
}`;

const shapeFragmentShader = `#version 300 es
precision highp float;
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
precision highp float;
uniform sampler2D u_layer;
uniform sampler2D u_white;
uniform sampler2D u_clip;
uniform vec2 u_size;
uniform vec3 u_tint;
out vec4 fragColor;
void main() {
  float w = texture(u_white, gl_FragCoord.xy / u_size).r;
  float inside = texture(u_clip, gl_FragCoord.xy / u_size).r;
  float factor = u_tint.x * (1.0 - u_tint.y * w) * mix(1.0, w, u_tint.z) * inside;
  fragColor = texelFetch(u_layer, ivec2(gl_FragCoord.xy), 0) * factor;
}`;

export const MSAA_SAMPLES = 4;
export const PASS_OFFSETS: readonly (readonly [number, number])[] = [[0, 0]];

const accumulateFragmentShader = `#version 300 es
precision highp float;
uniform sampler2D u_pass;
uniform float u_weight;
out vec4 fragColor;
void main() {
  fragColor = texelFetch(u_pass, ivec2(gl_FragCoord.xy), 0) * u_weight;
}`;

export function blendFactors(gl: WebGL2RenderingContext, blend: LayerBlend): [number, number, number, number] {
  return blend === "multiply" ? [gl.DST_COLOR, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA] : [gl.ONE, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA];
}

export function compositeTint(layer: Pick<CompositeLayer, "opacity" | "whitening">, whiteOpacity: number): [number, number, number] | null {
  if (!(layer.opacity > 0)) return null;
  switch (layer.whitening) {
    case "none":
      return [layer.opacity, 0, 0];
    case "dimmedInWhite":
      return [layer.opacity, whiteOpacity, 0];
    case "onlyInWhite":
      return whiteOpacity > 0 ? [layer.opacity, 0, 1] : null;
    case "outsideWhite":
      return [layer.opacity, 1, 0];
  }
}

function compile(gl: WebGL2RenderingContext, type: number, source: string): WebGLShader {
  const shader = gl.createShader(type)!;
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? "shader");
  return shader;
}

export function link(gl: WebGL2RenderingContext, vs: string, fs: string): WebGLProgram {
  const program = gl.createProgram();
  gl.attachShader(program, compile(gl, gl.VERTEX_SHADER, vs));
  gl.attachShader(program, compile(gl, gl.FRAGMENT_SHADER, fs));
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? "program");
  return program;
}

class LayerSurface {
  readonly samplesFramebuffer: WebGLFramebuffer;
  readonly samples: WebGLRenderbuffer;
  readonly framebuffer: WebGLFramebuffer;
  readonly texture: WebGLTexture;
  readonly passFramebuffer: WebGLFramebuffer;
  readonly passTexture: WebGLTexture;

  constructor(
    private readonly gl: WebGL2RenderingContext,
    readonly width: number,
    readonly height: number,
  ) {
    this.samples = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, this.samples);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, Math.min(MSAA_SAMPLES, gl.getParameter(gl.MAX_SAMPLES) as number), gl.RGBA8, width, height);
    this.samplesFramebuffer = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.samplesFramebuffer);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, this.samples);
    [this.texture, this.framebuffer] = textureTarget(gl, width, height);
    [this.passTexture, this.passFramebuffer] = textureTarget(gl, width, height);
  }

  resolve() {
    const { gl, width, height } = this;
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.samplesFramebuffer);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.passFramebuffer);
    gl.blitFramebuffer(0, 0, width, height, 0, 0, width, height, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
  }

  dispose() {
    this.gl.deleteRenderbuffer(this.samples);
    this.gl.deleteFramebuffer(this.samplesFramebuffer);
    this.gl.deleteFramebuffer(this.framebuffer);
    this.gl.deleteTexture(this.texture);
    this.gl.deleteFramebuffer(this.passFramebuffer);
    this.gl.deleteTexture(this.passTexture);
  }
}

function textureTarget(gl: WebGL2RenderingContext, width: number, height: number, filter: number = gl.NEAREST): [WebGLTexture, WebGLFramebuffer] {
  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, width, height);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
  const framebuffer = gl.createFramebuffer();
  gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.bindTexture(gl.TEXTURE_2D, null);
  return [texture, framebuffer];
}

type PixelBox = { x: number; y: number; width: number; height: number };

class WhiteSurface {
  readonly samplesFramebuffer: WebGLFramebuffer;
  readonly samples: WebGLRenderbuffer;
  readonly framebuffer: WebGLFramebuffer;
  readonly texture: WebGLTexture;

  constructor(
    private readonly gl: WebGL2RenderingContext,
    readonly width: number,
    readonly height: number,
  ) {
    this.samples = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, this.samples);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, Math.min(MSAA_SAMPLES, gl.getParameter(gl.MAX_SAMPLES) as number), gl.RGBA8, width, height);
    this.samplesFramebuffer = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.samplesFramebuffer);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, this.samples);
    [this.texture, this.framebuffer] = textureTarget(gl, width, height, gl.LINEAR);
  }

  paint(painter: LayerPainter, buffer: WebGLBuffer, vertexCount: number, box: PixelBox) {
    const gl = this.gl;
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(box.x, box.y, box.width, box.height);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.samplesFramebuffer);
    gl.viewport(0, 0, this.width, this.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.blendFuncSeparate(...blendFactors(gl, "normal"));
    painter.solid(buffer, vertexCount, [1, 1, 1, 1]);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.samplesFramebuffer);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.framebuffer);
    gl.blitFramebuffer(box.x, box.y, box.x + box.width, box.y + box.height, box.x, box.y, box.x + box.width, box.y + box.height, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
    gl.disable(gl.SCISSOR_TEST);
  }

  dispose() {
    this.gl.deleteRenderbuffer(this.samples);
    this.gl.deleteFramebuffer(this.samplesFramebuffer);
    this.gl.deleteFramebuffer(this.framebuffer);
    this.gl.deleteTexture(this.texture);
  }
}

type DrawnWhite = { surface: WhiteSurface; view: FrameView; generation: number; opacity: number };
type DrawnClip = { key: string; view: FrameView; surface: WhiteSurface; buffer: WebGLBuffer; vertexCount: number };

function sameView(a: FrameView, b: FrameView) {
  return a.centre.x === b.centre.x && a.centre.y === b.centre.y && a.pixelsPerMm === b.pixelsPerMm && a.width === b.width && a.height === b.height;
}

export function changedPixels(view: FrameView, bounds: [number, number, number, number]): PixelBox | null {
  const [minX, minY, maxX, maxY] = bounds;
  const left = Math.max(0, Math.floor((minX - view.centre.x) * view.pixelsPerMm + view.width / 2) - WHITE_BLEED_PIXELS);
  const right = Math.min(view.width, Math.ceil((maxX - view.centre.x) * view.pixelsPerMm + view.width / 2) + WHITE_BLEED_PIXELS);
  const bottom = Math.max(0, Math.floor((minY - view.centre.y) * view.pixelsPerMm + view.height / 2) - WHITE_BLEED_PIXELS);
  const top = Math.min(view.height, Math.ceil((maxY - view.centre.y) * view.pixelsPerMm + view.height / 2) + WHITE_BLEED_PIXELS);
  if (right <= left || top <= bottom) return null;
  return { x: left, y: bottom, width: right - left, height: top - bottom };
}

export class LayerPainter {
  private uniforms: Record<"origin" | "centre" | "pixelsPerMm" | "viewport" | "color", WebGLUniformLocation>;
  private vao: WebGLVertexArrayObject;
  view: FrameView = { centre: { x: 0, y: 0 }, pixelsPerMm: 1, width: 1, height: 1 };

  constructor(
    readonly gl: WebGL2RenderingContext,
    private readonly program: WebGLProgram,
  ) {
    const at = (name: string) => gl.getUniformLocation(program, `u_${name}`)!;
    this.uniforms = { origin: at("origin"), centre: at("centre"), pixelsPerMm: at("pixelsPerMm"), viewport: at("viewport"), color: at("color") };
    this.vao = gl.createVertexArray()!;
  }

  private use(buffer: WebGLBuffer, origin: [number, number]) {
    const gl = this.gl;
    gl.useProgram(this.program);
    gl.uniform2f(this.uniforms.origin, origin[0], origin[1]);
    gl.uniform2f(this.uniforms.centre, this.view.centre.x, this.view.centre.y);
    gl.uniform1f(this.uniforms.pixelsPerMm, this.view.pixelsPerMm);
    gl.uniform2f(this.uniforms.viewport, this.view.width, this.view.height);
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0);
  }

  meshBand(mesh: MeshBand, positions: readonly [number, number] | null) {
    const gl = this.gl;
    const [start, end] = positions ?? [0, mesh.layers.length];
    this.use(mesh.buffer, mesh.origin);
    gl.blendFuncSeparate(...blendFactors(gl, "normal"));
    for (let position = Math.min(end, mesh.layers.length) - 1; position >= Math.max(start, 0); position--) {
      const layer = mesh.layers[position];
      for (const chunk of layer.chunks) {
        gl.uniform4f(this.uniforms.color, layer.rgb[0], layer.rgb[1], layer.rgb[2], chunk.opacity);
        gl.drawArrays(gl.TRIANGLES, chunk.first, chunk.count);
      }
    }
    gl.bindVertexArray(null);
  }

  solid(buffer: WebGLBuffer, vertexCount: number, color: [number, number, number, number]) {
    const gl = this.gl;
    this.use(buffer, [0, 0]);
    gl.uniform4f(this.uniforms.color, ...color);
    gl.drawArrays(gl.TRIANGLES, 0, vertexCount);
    gl.bindVertexArray(null);
  }

  marks(batch: MarkBatch) {
    const gl = this.gl;
    this.use(batch.buffer, [0, 0]);
    for (let index = 0; index < batch.multiplies.length; index++) {
      const count = batch.ranges[index * 2 + 1];
      if (count === 0) continue;
      gl.blendFuncSeparate(...blendFactors(gl, batch.multiplies[index] ? "multiply" : "normal"));
      gl.uniform4f(this.uniforms.color, batch.colors[index * 4], batch.colors[index * 4 + 1], batch.colors[index * 4 + 2], batch.colors[index * 4 + 3]);
      gl.drawArrays(gl.TRIANGLES, batch.ranges[index * 2], count);
    }
    gl.bindVertexArray(null);
    gl.blendFuncSeparate(...blendFactors(gl, "normal"));
  }
}

export class CanvasCompositor {
  readonly painter: LayerPainter;
  private compositeProgram: WebGLProgram;
  private accumulateProgram: WebGLProgram;
  private accumulateUniforms: Record<"pass" | "weight", WebGLUniformLocation>;
  private compositeUniforms: Record<"layer" | "white" | "clip" | "size" | "tint", WebGLUniformLocation>;
  private emptyVao: WebGLVertexArrayObject;
  private surface: LayerSurface | null = null;
  private noWhite: WebGLTexture;
  private noClip: WebGLTexture;
  private clips = new Map<string, DrawnClip>();
  private white: { source: WhiteSource; buffer: WebGLBuffer; vertexCount: number } | null = null;
  private drawnWhite: DrawnWhite | null = null;
  lastFrame: FrameStats = { layersDrawn: 0, layersSkipped: 0, drawn: [], whiteRedraw: "none", whitePixels: 0, clipsPainted: 0 };

  constructor(readonly gl: WebGL2RenderingContext) {
    this.painter = new LayerPainter(gl, link(gl, shapeVertexShader, shapeFragmentShader));
    this.compositeProgram = link(gl, compositeVertexShader, compositeFragmentShader);
    const at = (name: string) => gl.getUniformLocation(this.compositeProgram, `u_${name}`)!;
    this.compositeUniforms = { layer: at("layer"), white: at("white"), clip: at("clip"), size: at("size"), tint: at("tint") };
    this.accumulateProgram = link(gl, compositeVertexShader, accumulateFragmentShader);
    this.accumulateUniforms = { pass: gl.getUniformLocation(this.accumulateProgram, "u_pass")!, weight: gl.getUniformLocation(this.accumulateProgram, "u_weight")! };
    this.emptyVao = gl.createVertexArray()!;
    this.noWhite = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.noWhite);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
    this.noClip = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.noClip);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([255, 255, 255, 255]));
    gl.bindTexture(gl.TEXTURE_2D, null);
  }

  private clipTexture(id: string, clip: LayerClip | undefined, view: FrameView, stats: FrameStats): WebGLTexture {
    if (!clip) return this.noClip;
    const drawn = this.clips.get(id);
    if (drawn && drawn.key === clip.key && sameView(drawn.view, view)) return drawn.surface.texture;
    let surface = drawn?.surface;
    let buffer = drawn?.buffer;
    let vertexCount = drawn?.vertexCount ?? 0;
    if (!surface || surface.width !== view.width || surface.height !== view.height) {
      surface?.dispose();
      surface = new WhiteSurface(this.gl, view.width, view.height);
    }
    if (!drawn || drawn.key !== clip.key) {
      if (buffer) this.gl.deleteBuffer(buffer);
      const triangles = clip.triangles();
      buffer = this.uploadVertices(triangles);
      vertexCount = triangles.length / 2;
    }
    this.painter.view = view;
    surface.paint(this.painter, buffer!, vertexCount, { x: 0, y: 0, width: view.width, height: view.height });
    stats.clipsPainted++;
    this.clips.set(id, { key: clip.key, view: { ...view, centre: { ...view.centre } }, surface, buffer: buffer!, vertexCount });
    return surface.texture;
  }

  private forgetClips(layers: readonly CompositeLayer[]) {
    const kept = new Set(layers.filter((layer) => layer.clip).map((layer) => layer.id));
    for (const [id, drawn] of this.clips) {
      if (kept.has(id)) continue;
      drawn.surface.dispose();
      this.gl.deleteBuffer(drawn.buffer);
      this.clips.delete(id);
    }
  }

  uploadVertices(vertices: Float32Array): WebGLBuffer {
    const gl = this.gl;
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    return buffer;
  }

  private surfaceOf(width: number, height: number) {
    if (this.surface && this.surface.width === width && this.surface.height === height) return this.surface;
    this.surface?.dispose();
    this.surface = new LayerSurface(this.gl, width, height);
    return this.surface;
  }

  setWhite(source: WhiteSource | null) {
    if (this.white && source && this.white.source.generation === source.generation && this.white.source.opacity === source.opacity) return;
    if (this.white) this.gl.deleteBuffer(this.white.buffer);
    if (source) {
      const triangles = source.triangles();
      this.white = { source, buffer: this.uploadVertices(triangles), vertexCount: triangles.length / 2 };
    } else this.white = null;
    if (!source) this.drawnWhite = null;
  }

  private whiteTexture(view: FrameView, stats: FrameStats): WebGLTexture {
    const white = this.white;
    if (!white || !(white.source.opacity > 0)) return this.noWhite;
    const source = white.source;
    const drawn = this.drawnWhite;
    if (drawn && sameView(drawn.view, view) && drawn.generation === source.generation && drawn.opacity === source.opacity) return drawn.surface.texture;
    const whole = { x: 0, y: 0, width: view.width, height: view.height };
    let box: PixelBox | null = whole;
    let surface: WhiteSurface;
    if (drawn && sameView(drawn.view, view)) {
      surface = drawn.surface;
      const change = source.change;
      if (change && change.since === drawn.generation && drawn.opacity === source.opacity && change.bounds) box = changedPixels(view, change.bounds);
    } else {
      drawn?.surface.dispose();
      surface = new WhiteSurface(this.gl, view.width, view.height);
    }
    this.painter.view = view;
    if (box) surface.paint(this.painter, white.buffer, white.vertexCount, box);
    stats.whiteRedraw = box === whole ? "full" : "partial";
    stats.whitePixels = box ? box.width * box.height : 0;
    this.drawnWhite = { surface, view: { ...view, centre: { ...view.centre } }, generation: source.generation, opacity: source.opacity };
    return surface.texture;
  }

  render(view: FrameView, layers: readonly CompositeLayer[], destination: WebGLFramebuffer | null) {
    const gl = this.gl;
    const stats: FrameStats = { layersDrawn: 0, layersSkipped: 0, drawn: [], whiteRedraw: "none", whitePixels: 0, clipsPainted: 0 };
    const whiteOpacity = this.white?.source.opacity ?? 0;
    const white = layers.some((layer) => layer.opacity > 0 && layer.whitening !== "none") ? this.whiteTexture(view, stats) : this.noWhite;
    gl.bindFramebuffer(gl.FRAMEBUFFER, destination);
    gl.viewport(0, 0, view.width, view.height);
    gl.disable(gl.SCISSOR_TEST);
    gl.clearColor(1, 1, 1, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.enable(gl.BLEND);
    const surface = this.surfaceOf(view.width, view.height);
    for (const layer of layers) {
      const tint = compositeTint(layer, whiteOpacity);
      if (!tint) {
        stats.layersSkipped++;
        continue;
      }
      const clip = this.clipTexture(layer.id, layer.clip, view, stats);
      this.paintLayer(surface, view, layer);
      gl.bindFramebuffer(gl.FRAMEBUFFER, destination);
      gl.viewport(0, 0, view.width, view.height);
      this.composite(surface, layer.blend, tint, layer.whitening === "none" ? this.noWhite : white, clip);
      stats.layersDrawn++;
      stats.drawn.push(layer.id);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.forgetClips(layers);
    this.lastFrame = stats;
  }

  private paintLayer(surface: LayerSurface, view: FrameView, layer: CompositeLayer) {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, surface.framebuffer);
    gl.viewport(0, 0, view.width, view.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    for (const [dx, dy] of PASS_OFFSETS) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, surface.samplesFramebuffer);
      gl.viewport(0, 0, view.width, view.height);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.blendFuncSeparate(...blendFactors(gl, "normal"));
      this.painter.view = { ...view, centre: { x: view.centre.x - dx / view.pixelsPerMm, y: view.centre.y - dy / view.pixelsPerMm } };
      layer.paint(this.painter);
      surface.resolve();
      gl.bindFramebuffer(gl.FRAMEBUFFER, surface.framebuffer);
      gl.viewport(0, 0, view.width, view.height);
      gl.useProgram(this.accumulateProgram);
      gl.blendFuncSeparate(gl.ONE, gl.ONE, gl.ONE, gl.ONE);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, surface.passTexture);
      gl.uniform1i(this.accumulateUniforms.pass, 0);
      gl.uniform1f(this.accumulateUniforms.weight, 1 / PASS_OFFSETS.length);
      gl.bindVertexArray(this.emptyVao);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.bindVertexArray(null);
      gl.bindTexture(gl.TEXTURE_2D, null);
    }
    this.painter.view = view;
  }

  private composite(surface: LayerSurface, blend: LayerBlend, tint: [number, number, number], white: WebGLTexture, clip: WebGLTexture) {
    const gl = this.gl;
    gl.useProgram(this.compositeProgram);
    gl.blendFuncSeparate(...blendFactors(gl, blend));
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, surface.texture);
    gl.uniform1i(this.compositeUniforms.layer, 0);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, white);
    gl.uniform1i(this.compositeUniforms.white, 1);
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D, clip);
    gl.uniform1i(this.compositeUniforms.clip, 2);
    gl.uniform2f(this.compositeUniforms.size, surface.width, surface.height);
    gl.uniform3f(this.compositeUniforms.tint, ...tint);
    gl.bindVertexArray(this.emptyVao);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindVertexArray(null);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, null);
  }
}

export class OffscreenTarget {
  readonly framebuffer: WebGLFramebuffer;
  private readonly renderbuffer: WebGLRenderbuffer;

  constructor(
    private readonly gl: WebGL2RenderingContext,
    readonly width: number,
    readonly height: number,
  ) {
    this.renderbuffer = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, this.renderbuffer);
    gl.renderbufferStorage(gl.RENDERBUFFER, gl.RGBA8, width, height);
    this.framebuffer = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.framebuffer);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, this.renderbuffer);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  readTopDown(): Uint8Array {
    return readTopDown(this.gl, this.framebuffer, this.width, this.height);
  }

  dispose() {
    this.gl.deleteFramebuffer(this.framebuffer);
    this.gl.deleteRenderbuffer(this.renderbuffer);
  }
}

export function readTopDown(gl: WebGL2RenderingContext, framebuffer: WebGLFramebuffer | null, width: number, height: number): Uint8Array {
  gl.bindFramebuffer(gl.READ_FRAMEBUFFER, framebuffer);
  const bottomUp = new Uint8Array(width * height * 4);
  gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, bottomUp);
  gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
  const rowBytes = width * 4;
  const topDown = new Uint8Array(bottomUp.length);
  for (let row = 0; row < height; row++) topDown.set(bottomUp.subarray((height - 1 - row) * rowBytes, (height - row) * rowBytes), row * rowBytes);
  return topDown;
}
