import { describe, expect, it } from "vitest";
import { type Draft, type Stores, load, save } from "./draft";

class FakeStorage implements Storage {
  private readonly items = new Map<string, string>();
  get length(): number {
    return this.items.size;
  }
  clear(): void {
    this.items.clear();
  }
  getItem(key: string): string | null {
    return this.items.get(key) ?? null;
  }
  key(index: number): string | null {
    return [...this.items.keys()][index] ?? null;
  }
  removeItem(key: string): void {
    this.items.delete(key);
  }
  setItem(key: string, value: string): void {
    this.items.set(key, value);
  }
}

const tabOf = (browser: Storage): Stores => ({ tab: new FakeStorage(), browser });

const written: Draft = {
  example: "cottage",
  edition: "bedrock",
  target: "1.21.0",
  source: "struct s size=3x3\n",
};

describe("a kept draft", () => {
  it("is what the same tab and a new one open with", () => {
    const first = tabOf(new FakeStorage());
    expect(save(() => first, written)).toBe(true);
    expect(load(() => first)).toEqual(written);
    expect(load(() => tabOf(first.browser))).toEqual(written);
  });

  it("is a tab's own while another tab keeps a later one", () => {
    const first = tabOf(new FakeStorage());
    const second = tabOf(first.browser);
    const later: Draft = { ...written, source: "struct later size=3x3\n" };
    save(() => first, written);
    save(() => second, later);
    expect(load(() => first)).toEqual(written);
    expect(load(() => tabOf(first.browser))).toEqual(later);
  });

  it("holds no source while the text is the example's", () => {
    const stores = tabOf(new FakeStorage());
    const chosen: Draft = { example: "vault", edition: "java", target: "latest" };
    save(() => stores, chosen);
    expect(load(() => stores)).toEqual(chosen);
  });
});

describe("no draft", () => {
  it("is found where nothing readable is kept", () => {
    for (const text of ["", "{", "null", "[]", '{"example":"cottage"}']) {
      const stores = tabOf(new FakeStorage());
      save(() => stores, written);
      const key = stores.tab.key(0) ?? "";
      stores.tab.setItem(key, text);
      stores.browser.setItem(key, text);
      expect(load(() => stores), text).toBeUndefined();
    }
  });

  it("is found or kept where the browser blocks storage", () => {
    const blocked = (): Stores => {
      throw new DOMException("denied", "SecurityError");
    };
    expect(load(blocked)).toBeUndefined();
    expect(save(blocked, written)).toBe(false);
  });
});
