import assert from "node:assert/strict";
import test from "node:test";
import { mergeLines, shift } from "../dist/marks.js";

test("选区里同一行的几个字框并成一个，不同行分开", () => {
  const rects = [
    { x: 72, y: 700, width: 40, height: 11 },
    { x: 114, y: 700.4, width: 60, height: 11 },
    { x: 72, y: 685, width: 90, height: 11 },
  ];
  const lines = mergeLines(rects);
  assert.equal(lines.length, 2);
  assert.deepEqual(lines[0], { x: 72, y: 700, width: 102, height: 11.4 });
  assert.equal(lines[1].y, 685);
});

test("隔得远的同一行两段不并（两栏）", () => {
  const lines = mergeLines([{ x: 72, y: 700, width: 100, height: 11 }, { x: 320, y: 700, width: 100, height: 11 }]);
  assert.equal(lines.length, 2);
});

test("挪一个标注：框和线一起挪", () => {
  const moved = shift({ rects: [{ x: 10, y: 20, width: 5, height: 5 }], points: [[{ x: 1, y: 2 }, { x: 3, y: 4 }]] }, 2, -1);
  assert.deepEqual(moved.rects[0], { x: 12, y: 19, width: 5, height: 5 });
  assert.deepEqual(moved.points[0][1], { x: 5, y: 3 });
  assert.equal(shift({ rects: [] }, 1, 1).points, undefined);
});
