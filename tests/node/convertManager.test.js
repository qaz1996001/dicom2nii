/**
 * Tests for ConvertManager class
 *
 * Tests the JsConvertManager NAPI-RS bindings.
 */

import { describe, it, expect, beforeAll, afterAll, afterEach } from 'vitest';
import {
  getBinding,
  isBindingAvailable,
  getTestDataDir,
  createTempDir,
  cleanupTempDir,
} from './setup.js';

describe('ConvertManager', () => {
  let binding;

  beforeAll(() => {
    binding = getBinding();
  });

  describe.runIf(isBindingAvailable())('constructor', () => {
    it('class exists', () => {
      expect(typeof binding.ConvertManager).toBe('function');
    });

    it('can be instantiated', () => {
      const manager = new binding.ConvertManager();
      expect(manager).toBeDefined();
      expect(manager).not.toBeNull();
    });

    it('creates independent instances', () => {
      const manager1 = new binding.ConvertManager();
      const manager2 = new binding.ConvertManager();

      expect(manager1).not.toBe(manager2);
    });
  });

  describe.runIf(isBindingAvailable())('strategyCount', () => {
    it('method exists', () => {
      const manager = new binding.ConvertManager();
      expect(typeof manager.strategyCount).toBe('function');
    });

    it('returns a number', () => {
      const manager = new binding.ConvertManager();
      const count = manager.strategyCount();
      expect(typeof count).toBe('number');
    });

    it('returns positive number', () => {
      const manager = new binding.ConvertManager();
      const count = manager.strategyCount();
      expect(count).toBeGreaterThan(0);
    });

    it('returns consistent value', () => {
      const manager = new binding.ConvertManager();
      const count1 = manager.strategyCount();
      const count2 = manager.strategyCount();
      expect(count1).toBe(count2);
    });

    it('same across instances', () => {
      const manager1 = new binding.ConvertManager();
      const manager2 = new binding.ConvertManager();
      expect(manager1.strategyCount()).toBe(manager2.strategyCount());
    });
  });

  describe.runIf(isBindingAvailable())('identifySeries', () => {
    it('method exists', () => {
      const manager = new binding.ConvertManager();
      expect(typeof manager.identifySeries).toBe('function');
    });

    it('returns a promise', () => {
      const manager = new binding.ConvertManager();
      const result = manager.identifySeries('/nonexistent.dcm');
      expect(result).toBeInstanceOf(Promise);
    });

    it('rejects for non-existent file', async () => {
      const manager = new binding.ConvertManager();
      await expect(
        manager.identifySeries('/nonexistent/file.dcm')
      ).rejects.toThrow();
    });

    it('rejects for empty path', async () => {
      const manager = new binding.ConvertManager();
      await expect(manager.identifySeries('')).rejects.toThrow();
    });
  });

  describe.runIf(isBindingAvailable())('processDirectory', () => {
    it('method exists', () => {
      const manager = new binding.ConvertManager();
      expect(typeof manager.processDirectory).toBe('function');
    });

    it('returns a promise', () => {
      const manager = new binding.ConvertManager();
      const result = manager.processDirectory('/nonexistent', '/output');
      expect(result).toBeInstanceOf(Promise);
    });

    it('rejects for non-existent input', async () => {
      const manager = new binding.ConvertManager();
      await expect(
        manager.processDirectory('/nonexistent/input', '/tmp/output')
      ).rejects.toThrow();
    });
  });
});

describe.runIf(isBindingAvailable())('convertDirectory convenience function', () => {
  let binding;

  beforeAll(() => {
    binding = getBinding();
  });

  it('function exists', () => {
    expect(typeof binding.convertDirectory).toBe('function');
  });

  it('returns a promise', () => {
    const result = binding.convertDirectory('/nonexistent', '/output');
    expect(result).toBeInstanceOf(Promise);
  });

  it('rejects for non-existent input', async () => {
    await expect(
      binding.convertDirectory('/nonexistent/input', '/tmp/output')
    ).rejects.toThrow();
  });
});

describe.runIf(isBindingAvailable())('ConvertManager with test data', () => {
  let binding;
  let testDataDir;
  let tempDir;

  beforeAll(() => {
    binding = getBinding();
    testDataDir = getTestDataDir();
  });

  afterEach(() => {
    if (tempDir) {
      cleanupTempDir(tempDir);
      tempDir = null;
    }
  });

  describe.skipIf(!getTestDataDir())('with real DICOM directory', () => {
    it('processDirectory returns StudyConversionResult', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();

      const result = await manager.processDirectory(testDataDir, tempDir);

      expect(result).toBeDefined();
      expect(typeof result.studyFolder).toBe('string');
      expect(typeof result.totalFiles).toBe('number');
      expect(typeof result.totalSeries).toBe('number');
      expect(typeof result.successful).toBe('number');
      expect(typeof result.failed).toBe('number');
    });

    it('result has expected methods', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();

      const result = await manager.processDirectory(testDataDir, tempDir);

      expect(typeof result.isComplete).toBe('function');
      expect(typeof result.successRate).toBe('function');
    });

    it('isComplete returns boolean', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();

      const result = await manager.processDirectory(testDataDir, tempDir);

      expect(typeof result.isComplete()).toBe('boolean');
    });

    it('successRate returns number between 0 and 100', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();

      const result = await manager.processDirectory(testDataDir, tempDir);
      const rate = result.successRate();

      expect(typeof rate).toBe('number');
      expect(rate).toBeGreaterThanOrEqual(0);
      expect(rate).toBeLessThanOrEqual(100);
    });

    it('counts are non-negative', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();

      const result = await manager.processDirectory(testDataDir, tempDir);

      expect(result.totalFiles).toBeGreaterThanOrEqual(0);
      expect(result.totalSeries).toBeGreaterThanOrEqual(0);
      expect(result.successful).toBeGreaterThanOrEqual(0);
      expect(result.failed).toBeGreaterThanOrEqual(0);
    });

    it('successful + failed <= totalSeries', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();

      const result = await manager.processDirectory(testDataDir, tempDir);

      expect(result.successful + result.failed).toBeLessThanOrEqual(
        result.totalSeries
      );
    });
  });
});

describe.runIf(isBindingAvailable())('ConvertManager edge cases', () => {
  let binding;
  let tempDir;

  beforeAll(() => {
    binding = getBinding();
  });

  afterEach(() => {
    if (tempDir) {
      cleanupTempDir(tempDir);
      tempDir = null;
    }
  });

  it('handles empty directory gracefully', async () => {
    tempDir = createTempDir();
    const emptyDir = createTempDir();
    const manager = new binding.ConvertManager();

    try {
      const result = await manager.processDirectory(emptyDir, tempDir);
      // If it succeeds, should show 0 files
      expect(result.totalFiles).toBe(0);
    } catch (error) {
      // It may throw for empty input, which is also acceptable
      expect(error).toBeDefined();
    } finally {
      cleanupTempDir(emptyDir);
    }
  });
});
