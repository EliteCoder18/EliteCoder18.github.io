import * as THREE from "three";

import { COIN_HALF_DEPTH, COIN_RADIUS, createCables, createCoin, createMachine, softLightTexture } from "./models.mjs";

const FLOOR = -1.35;

function plane(size, material) {
  const mesh = new THREE.Mesh(new THREE.PlaneGeometry(size, size), material);
  mesh.rotation.x = -Math.PI / 2;
  return mesh;
}

function lightAt(scene, color, intensity, position) {
  const light = new THREE.DirectionalLight(color, intensity);
  light.position.set(...position);
  scene.add(light);
}

export function createExhibit(canvas) {
  const renderer = new THREE.WebGLRenderer({ canvas, alpha: true, antialias: true });
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.14;
  const scene = new THREE.Scene();
  const camera = new THREE.OrthographicCamera(-3, 3, 3, -3, 0.1, 45);
  const machine = createMachine();
  const bitcoin = createCoin();
  const { cables, cableMaterial } = createCables(machine.body);

  scene.add(new THREE.HemisphereLight(0xe2ddff, 0x443027, 2.2));
  lightAt(scene, 0xffdfba, 3.8, [3, 7, 3]);
  lightAt(scene, 0xff8b42, 3.0, [-4, 2, -3]);
  lightAt(scene, 0xadc4ec, 1.45, [-4, 4, 4]);

  const floor = plane(35, new THREE.MeshStandardMaterial({ color: 0x211b18, roughness: 1 }));
  floor.position.y = FLOOR - 0.014;
  const grid = new THREE.GridHelper(28, 56, 0x78513a, 0x563c31);
  grid.material.transparent = true;
  grid.position.y = FLOOR + 0.001;

  const texture = softLightTexture();
  const baseShadow = plane(5.5, new THREE.MeshBasicMaterial({
    map: texture, transparent: true, color: 0x0d0906, opacity: 0.68, depthWrite: false,
  }));
  baseShadow.position.y = FLOOR + 0.01;

  const coinShadow = plane(2.35, new THREE.MeshBasicMaterial({
    map: texture, transparent: true, color: 0x120a05, depthWrite: false,
  }));
  coinShadow.position.y = FLOOR + 0.02;

  const pool = plane(2.95, new THREE.MeshBasicMaterial({
    map: texture, transparent: true, color: 0xff7e21, blending: THREE.AdditiveBlending, depthWrite: false,
  }));
  pool.position.y = FLOOR + 0.028;

  const halo = new THREE.Sprite(new THREE.SpriteMaterial({
    map: texture, transparent: true, color: 0xff7619, blending: THREE.AdditiveBlending,
    depthTest: true, depthWrite: false,
  }));
  const energy = new THREE.PointLight(0xff7423, 0, 6);
  const shock = new THREE.Mesh(
    new THREE.RingGeometry(0.94, 1, 72),
    new THREE.MeshBasicMaterial({ color: 0xffa159, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending }),
  );
  shock.rotation.x = -Math.PI / 2;
  shock.position.y = FLOOR + 0.036;

  scene.add(floor, grid, baseShadow, coinShadow, pool, machine.body, bitcoin.coin, halo, energy, shock);

  let aspect = 1;
  let previousSize = "";

  return {
    resize(width, height) {
      const pixelRatio = Math.min(window.devicePixelRatio || 1, 1.65, Math.sqrt(950000 / (width * height)));
      const size = `${width}:${height}:${pixelRatio}`;
      if (size === previousSize) return;
      previousSize = size;
      aspect = width / Math.max(1, height);
      renderer.setPixelRatio(pixelRatio);
      renderer.setSize(width, height, false);
    },

    render(pose, position) {
      const { open, wires, coin, charge, height, release, orbit, impact } = pose;
      const moveBack = release * 0.92;
      machine.body.position.set(-moveBack, 0, -moveBack * 0.65);
      machine.body.scale.setScalar(1 - 0.16 * release);
      machine.lid.rotation.x = -open * 1.86;
      machine.seam.emissiveIntensity = 0.34 + 1.36 * charge;
      machine.litTrace.emissiveIntensity = 0.12 + 1.15 * charge;
      cableMaterial.emissiveIntensity = 0.2 + 1.12 * charge;

      for (const [index, cable] of cables.entries()) {
        const { geometry } = cable.tube;
        cable.tube.visible = wires > 0.002;
        geometry.setDrawRange(0, Math.floor(geometry.index.count * wires / 30) * 30);

        for (const [dot, pulse] of cable.pulses.entries()) {
          const travel = (position * 1.55 + index * 0.173 + dot * 0.49) % 1;
          pulse.visible = wires > 0.04 && travel < wires && charge > 0.015;
          if (!pulse.visible) continue;
          pulse.position.copy(cable.path.getPointAt(travel));
          pulse.scale.setScalar(0.022 + 0.015 * charge);
        }
      }

      const rise = Math.max(0, (coin - 0.12) / 0.88);
      const x = 0.95 * release;
      const z = -0.10 + 0.83 * rise + 1.18 * release;
      const pitch = -Math.PI / 2 * (1 - rise + release);
      const clearance = COIN_RADIUS * Math.cos(pitch) + COIN_HALF_DEPTH * Math.abs(Math.sin(pitch));
      const ground = FLOOR + clearance + 0.019;
      const y = release > 0 ? ground + (1.28 - ground) * height : 0.06 + 1.22 * rise;
      bitcoin.coin.visible = coin > 0.11;
      bitcoin.coin.position.set(x, y, z);
      bitcoin.coin.scale.setScalar(0.2 + coin * 0.8);
      bitcoin.coin.rotation.set(pitch, rise * (1 - release) * (0.18 + orbit * 0.43), release * 0.83, "YXZ");
      bitcoin.face.emissiveIntensity = 0.075 + 0.55 * charge;
      bitcoin.rim.emissiveIntensity = 0.1 + 1.2 * charge;

      halo.position.set(x, y, z - 0.14);
      halo.visible = charge > 0.02;
      halo.scale.setScalar(1.45 + charge * 1.65);
      halo.material.opacity = 0.37 * charge * (1 - release * 0.37);
      energy.position.set(x, y + 0.06, z + 0.29);
      energy.intensity = (coin * 0.55 + charge * 6.2) * (1 - release * 0.35);

      grid.material.opacity = 0.14 + release * 0.24;
      baseShadow.position.x = -moveBack;
      baseShadow.position.z = -moveBack * 0.65;
      coinShadow.position.x = pool.position.x = shock.position.x = x;
      coinShadow.position.z = pool.position.z = shock.position.z = z;
      coinShadow.material.opacity = coin * (0.22 + 0.46 * release);
      pool.material.opacity = charge * (0.1 + release * 0.35 + impact * 0.24);
      shock.visible = impact > 0.002;
      shock.material.opacity = Math.min(0.72, impact);
      shock.scale.setScalar(0.62 + (1 - impact) * 1.54);

      const yaw = 0.63 - orbit * 0.18;
      camera.position.set(Math.sin(yaw) * 7.7, 4.85 + release * 1.1, Math.cos(yaw) * 7.7);
      camera.lookAt(release * 0.1, -0.34 + open * 0.82 - release * 0.64, release * 0.65);
      const halfHeight = (2.06 + open * 0.69 + release * 0.13) * Math.max(1, 0.86 / aspect);
      camera.left = -halfHeight * aspect;
      camera.right = halfHeight * aspect;
      camera.top = halfHeight;
      camera.bottom = -halfHeight;
      camera.updateProjectionMatrix();
      renderer.render(scene, camera);
    },
  };
}
