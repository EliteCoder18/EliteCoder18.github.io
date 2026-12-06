import * as THREE from "three";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";

const copper = new THREE.MeshStandardMaterial({ color: 0xd38442, roughness: 0.42, metalness: 0.58 });
const graphite = new THREE.MeshStandardMaterial({ color: 0x333031, roughness: 0.39, metalness: 0.54 });
const darkMetal = new THREE.MeshStandardMaterial({ color: 0x222023, roughness: 0.54, metalness: 0.5 });
const warmMetal = new THREE.MeshStandardMaterial({ color: 0x443126, roughness: 0.43, metalness: 0.53 });

function box(parent, size, position, material, radius = 0) {
  const geometry = radius
    ? new RoundedBoxGeometry(...size, 1, radius)
    : new THREE.BoxGeometry(...size);
  const mesh = new THREE.Mesh(geometry, material);
  mesh.position.set(...position);
  parent.add(mesh);
  return mesh;
}

function route(parent, points, y, material, width) {
  for (let i = 1; i < points.length; i += 1) {
    const [x1, z1] = points[i - 1];
    const [x2, z2] = points[i];
    const length = Math.hypot(x2 - x1, z2 - z1);
    const trace = box(parent, [length + width, 0.008, width], [(x1 + x2) / 2, y, (z1 + z2) / 2], material);
    trace.rotation.y = -Math.atan2(z2 - z1, x2 - x1);
  }
}

export function createMachine() {
  const body = new THREE.Group();
  const seam = new THREE.MeshStandardMaterial({
    color: 0xbd5b23, emissive: 0xff490a, emissiveIntensity: 0.36, roughness: 0.34, metalness: 0.37,
  });
  const board = new THREE.MeshStandardMaterial({ color: 0x393726, roughness: 0.62, metalness: 0.3 });
  const etched = new THREE.MeshStandardMaterial({ color: 0x9d694a, roughness: 0.44, metalness: 0.65 });
  const litTrace = new THREE.MeshStandardMaterial({
    color: 0xb46c39, emissive: 0xf55212, emissiveIntensity: 0.15, roughness: 0.45, metalness: 0.68,
  });

  box(body, [2.7, 0.34, 2.12], [0, -0.94, 0], darkMetal, 0.065);
  box(body, [2.88, 0.32, 2.25], [0, -0.69, 0], graphite, 0.075);
  box(body, [2.8, 0.095, 2.19], [0, -0.49, 0], seam, 0.025);
  box(body, [2.86, 0.29, 2.25], [0, -0.32, 0], graphite, 0.06);
  box(body, [2.52, 0.09, 1.91], [0, -0.17, 0], board, 0.025);

  const chipZ = -0.1;
  box(body, [0.79, 0.09, 0.62], [0, -0.08, chipZ], darkMetal, 0.028);
  box(body, [0.59, 0.028, 0.43], [0, -0.019, chipZ], warmMetal, 0.025);
  box(body, [0.43, 0.012, 0.26], [0, 0.003, chipZ], etched, 0.008);

  for (const side of [-1, 1]) {
    for (let pin = 0; pin < 5; pin += 1) {
      const z = chipZ - 0.23 + pin * 0.105;
      box(body, [0.17, 0.025, 0.035], [side * 0.43, -0.104, z], copper);
      route(body, [[side * 0.49, z], [side * (0.6 + pin * 0.064), z],
        [side * (0.6 + pin * 0.064), z + 0.31], [side * 1.12, z + 0.31]], -0.116, litTrace, 0.016);
    }

    box(body, [0.31, 0.145, 0.34], [side * 1.05, -0.06, 0.65], darkMetal, 0.035);
    for (let pin = 0; pin < 3; pin += 1) {
      box(body, [0.055, 0.026, 0.17], [side * 1.05 + (pin - 1) * 0.08, 0.025, 0.66], copper, 0.006);
    }
    for (let index = 0; index < 3; index += 1) {
      box(body, [0.16, 0.055, 0.14], [side * (0.67 + index * 0.19), -0.087, -0.64], graphite, 0.016);
    }

    const hinge = new THREE.Mesh(new THREE.CylinderGeometry(0.09, 0.09, 0.53, 20), warmMetal);
    hinge.rotation.z = Math.PI / 2;
    hinge.position.set(side * 0.89, -0.12, -1.08);
    body.add(hinge);

    for (let slot = 0; slot < 4; slot += 1) {
      box(body, [0.17, 0.035, 0.012], [side * 0.68 + (slot - 1.5) * 0.22, -0.71, 1.13], darkMetal);
    }
  }

  const lid = new THREE.Group();
  lid.position.set(0, -0.055, -1.08);
  body.add(lid);
  box(lid, [2.91, 0.31, 2.24], [0, 0.115, 1.08], graphite, 0.075);
  box(lid, [2.67, 0.055, 2.01], [0, 0.282, 1.08], darkMetal, 0.025);
  box(lid, [2.36, 0.028, 1.71], [0, 0.292, 1.08], graphite, 0.018);
  box(lid, [1.02, 0.032, 0.73], [0, 0.318, 1.06], warmMetal, 0.021);
  box(lid, [0.86, 0.02, 0.59], [0, 0.343, 1.06], darkMetal, 0.014);

  for (const side of [-1, 1]) {
    for (let index = 0; index < 7; index += 1) {
      const z = 0.65 + index * 0.135;
      const edge = side * (0.65 + (index % 4) * 0.135);
      route(lid, [[side * 0.51, z], [edge, z], [edge, z + (index < 4 ? -0.25 : 0.24)],
        [side * 1.12, z + (index < 4 ? -0.25 : 0.24)]], 0.314, etched, 0.01);
    }
  }

  return { body, lid, seam, litTrace };
}

function textureFromCanvas(size, paint) {
  const canvas = document.createElement("canvas");
  canvas.width = size;
  canvas.height = size;
  const context = canvas.getContext("2d");
  paint(context, size);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

function coinFace() {
  return textureFromCanvas(512, (context, size) => {
    const middle = size / 2;
    const gold = context.createLinearGradient(65, 60, 440, 475);
    gold.addColorStop(0, "#ffdf9e");
    gold.addColorStop(0.32, "#d9913b");
    gold.addColorStop(0.62, "#eeaf57");
    gold.addColorStop(1, "#b26527");
    context.fillStyle = gold;
    context.fillRect(0, 0, size, size);

    for (const [radius, width, color] of [[237, 9, "#744018"], [222, 4, "#ffdd90"], [203, 2, "#965223"], [184, 4, "#a9632b"]]) {
      context.beginPath();
      context.arc(middle, middle, radius, 0, Math.PI * 2);
      context.strokeStyle = color;
      context.lineWidth = width;
      context.stroke();
    }

    context.translate(middle, middle);
    for (let index = 0; index < 56; index += 1) {
      context.rotate(Math.PI / 28);
      context.fillStyle = index % 4 === 0 ? "#744318" : "#9e612d";
      context.fillRect(-1.5, 206, 3, index % 4 === 0 ? 12 : 7);
    }

    context.rotate(-0.2);
    const glyph = new Path2D("M -66 -83 H 24 C 77 -83 88 -23 29 -9 H -39 M -39 -83 V 84 M -66 84 H 33 C 110 84 110 -9 29 -9 M -18 -111 V -84 M 19 -111 V -84 M -18 84 V 111 M 19 84 V 111");
    context.lineJoin = "round";
    context.lineCap = "square";
    context.translate(4, 4);
    context.strokeStyle = "#864313";
    context.lineWidth = 24;
    context.stroke(glyph);
    context.translate(-4, -4);
    context.strokeStyle = "#ffdf91";
    context.lineWidth = 20;
    context.stroke(glyph);
    context.strokeStyle = "#f9be53";
    context.lineWidth = 13;
    context.stroke(glyph);
  });
}

export const COIN_RADIUS = 0.72;
export const COIN_HALF_DEPTH = 0.103;

export function createCoin() {
  const coin = new THREE.Group();
  const edge = new THREE.MeshStandardMaterial({ color: 0xd28b3d, roughness: 0.31, metalness: 0.73 });
  const rim = new THREE.MeshStandardMaterial({
    color: 0xfbc570, roughness: 0.27, metalness: 0.58, emissive: 0xa95216, emissiveIntensity: 0.1,
  });
  const map = coinFace();
  const face = new THREE.MeshStandardMaterial({
    map, emissiveMap: map, emissive: 0xffa232, emissiveIntensity: 0.08, roughness: 0.49, metalness: 0.38,
  });
  const core = new THREE.Mesh(new THREE.CylinderGeometry(COIN_RADIUS, COIN_RADIUS, COIN_HALF_DEPTH * 2, 80), edge);
  core.rotation.x = Math.PI / 2;
  coin.add(core);

  for (const side of [-1, 1]) {
    const plate = new THREE.Mesh(new THREE.CircleGeometry(COIN_RADIUS - 0.028, 80), face);
    plate.position.z = side * (COIN_HALF_DEPTH + 0.005);
    plate.rotation.y = side < 0 ? Math.PI : 0;
    coin.add(plate);
    const ring = new THREE.Mesh(new THREE.TorusGeometry(COIN_RADIUS - 0.021, 0.022, 7, 80), rim);
    ring.position.z = side * (COIN_HALF_DEPTH - 0.014);
    coin.add(ring);
  }

  const ridges = new THREE.InstancedMesh(new THREE.BoxGeometry(0.022, 0.021, 0.16), rim, 72);
  const position = new THREE.Object3D();
  for (let index = 0; index < ridges.count; index += 1) {
    const angle = index * Math.PI * 2 / ridges.count;
    position.position.set(Math.cos(angle) * COIN_RADIUS, Math.sin(angle) * COIN_RADIUS, 0);
    position.rotation.z = angle;
    position.updateMatrix();
    ridges.setMatrixAt(index, position.matrix);
  }
  coin.add(ridges);
  return { coin, face, rim };
}

export function createCables(parent) {
  const pin = new THREE.SphereGeometry(1, 10, 8);
  const cableMaterial = new THREE.MeshStandardMaterial({
    color: 0xad6945, metalness: 0.53, roughness: 0.43, emissive: 0xff641d, emissiveIntensity: 0.15,
  });
  const light = new THREE.MeshBasicMaterial({ color: 0xffbf68 });
  const cables = [];

  for (const side of [-1, 1]) {
    for (let index = 0; index < 3; index += 1) {
      const bend = index * 0.18;
      const path = new THREE.CatmullRomCurve3([
        new THREE.Vector3(side * (0.97 + index * 0.077), 0.04, 0.65),
        new THREE.Vector3(side * (1.28 + bend), 0.40, 0.74 - bend),
        new THREE.Vector3(side * (1.30 + bend), 0.95 + bend, 0.42 - bend),
        new THREE.Vector3(side * (0.89 + bend * 0.38), 1.25 + bend, 0.56 - bend),
        new THREE.Vector3(side * (0.62 + bend * 0.33), 1.04 + bend * 0.61, 0.75 - bend * 0.54),
      ]);
      const geometry = new THREE.TubeGeometry(path, 34, index === 1 ? 0.021 : 0.014, 5, false);
      const tube = new THREE.Mesh(geometry, cableMaterial);
      const pulses = [new THREE.Mesh(pin, light), new THREE.Mesh(pin, light)];
      parent.add(tube, ...pulses);
      cables.push({ path, tube, pulses });
    }
  }

  return { cables, cableMaterial };
}

export function softLightTexture() {
  return textureFromCanvas(128, (context, size) => {
    const center = size / 2;
    const glow = context.createRadialGradient(center, center, 0, center, center, center);
    glow.addColorStop(0, "rgba(255, 255, 255, 1)");
    glow.addColorStop(0.32, "rgba(255, 255, 255, 0.35)");
    glow.addColorStop(1, "rgba(255, 255, 255, 0)");
    context.fillStyle = glow;
    context.fillRect(0, 0, size, size);
  });
}
