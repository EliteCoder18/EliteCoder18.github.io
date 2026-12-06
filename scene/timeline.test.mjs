import assert from "node:assert/strict";
import test from "node:test";

import { readChapter, sampleStory } from "./timeline.mjs";

test("chapter progress follows anchors and settles in long sections", () => {
  const anchors = [0, 800, 1500, 3800, 6000, 6800, 7500];
  assert.deepEqual(readChapter(0, anchors, 500), { chapter: 0, progress: 0 });
  assert.deepEqual(readChapter(1000, anchors, 500), { chapter: 1, progress: 0.4 });
  assert.deepEqual(readChapter(2500, anchors, 500), { chapter: 2, progress: 1 });
  assert.deepEqual(readChapter(9000, anchors, 500), { chapter: 6, progress: 1 });
});

test("charging continues across a long chapter", () => {
  const anchors = [0, 800, 1500, 3800, 6000, 6800, 7500];
  assert.deepEqual(readChapter(4900, anchors, 500), { chapter: 3, progress: 0.5 });
});

test("the enclosure opens before the cables and charge engage", () => {
  const start = sampleStory(0, 0);
  const open = sampleStory(1, 1);
  const wired = sampleStory(2, 1);
  assert.equal(start.open, 0);
  assert.equal(start.coin, 0);
  assert.equal(open.open, 1);
  assert.equal(open.wires, 0);
  assert.equal(wired.wires, 1);
  assert.ok(wired.coin > 0);
  assert.ok(wired.charge > 0 && wired.charge < 1);
  assert.equal(sampleStory(4, 1).charge, 1);
});

test("the coin drops after release, impacts once, then settles", () => {
  const ready = sampleStory(5, 1);
  const falling = sampleStory(6, 0.4);
  const impact = sampleStory(6, 0.7);
  const landed = sampleStory(6, 1);
  assert.equal(ready.height, 1);
  assert.ok(falling.height > 0 && falling.height < 1);
  assert.ok(impact.impact > 0);
  assert.equal(landed.height, 0);
  assert.equal(landed.impact, 0);
  assert.equal(landed.wires, 0);
  assert.ok(landed.charge > 0);
});

test("chapter boundaries are continuous and reversible", () => {
  for (let chapter = 0; chapter < 6; chapter += 1) {
    assert.deepEqual(sampleStory(chapter, 1), sampleStory(chapter + 1, 0));
  }
});
