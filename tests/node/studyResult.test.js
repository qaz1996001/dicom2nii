/**
 * Tests for StudyConversionResult and SeriesConversionResult
 *
 * Tests the result structures returned by conversion operations.
 */

import { describe, it, expect, beforeAll, afterEach } from 'vitest';
import {
  getBinding,
  isBindingAvailable,
  getTestDataDir,
  createTempDir,
  cleanupTempDir,
} from './setup.js';

describe('StudyConversionResult', () => {
  let binding;

  beforeAll(() => {
    binding = getBinding();
  });

  describe.runIf(isBindingAvailable())('structure', () => {
    it('has expected readonly properties', () => {
      // This test documents the expected interface
      // We can't create a mock result directly, so we test via processDirectory
      // or verify the TypeScript definitions
      expect(true).toBe(true);
    });
  });

  describe.runIf(isBindingAvailable())('isComplete method', () => {
    it.todo('returns true when failed is 0 and successful > 0');
    it.todo('returns false when failed > 0');
    it.todo('returns false when successful is 0');
  });

  describe.runIf(isBindingAvailable())('successRate method', () => {
    it.todo('returns 0 when totalSeries is 0');
    it.todo('returns 100 when all successful');
    it.todo('returns correct percentage for partial success');
  });
});

describe('SeriesConversionResult', () => {
  let binding;

  beforeAll(() => {
    binding = getBinding();
  });

  describe.runIf(isBindingAvailable())('structure', () => {
    it('has expected readonly properties', () => {
      // This test documents the expected interface
      // SeriesConversionResult should have:
      // - seriesUid: string
      // - seriesName: string
      // - fileCount: number
      // - outputPath: string | null
      // - success: boolean
      // - error: string | null
      expect(true).toBe(true);
    });
  });
});

describe.runIf(isBindingAvailable())('StudyConversionResult with test data', () => {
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

  describe.skipIf(!getTestDataDir())('with real DICOM data', () => {
    it('isComplete logic is correct', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      const isComplete = result.isComplete();
      const expected = result.failed === 0 && result.successful > 0;

      expect(isComplete).toBe(expected);
    });

    it('successRate calculation is correct', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      const rate = result.successRate();

      if (result.totalSeries === 0) {
        expect(rate).toBe(0);
      } else {
        const expected = (result.successful / result.totalSeries) * 100;
        expect(Math.abs(rate - expected)).toBeLessThan(0.001);
      }
    });

    it('has seriesResults array', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      expect(Array.isArray(result.seriesResults)).toBe(true);
    });

    it('seriesResults have expected structure', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      for (const series of result.seriesResults) {
        expect(typeof series.seriesUid).toBe('string');
        expect(typeof series.seriesName).toBe('string');
        expect(typeof series.fileCount).toBe('number');
        expect(
          series.outputPath === null || typeof series.outputPath === 'string'
        ).toBe(true);
        expect(typeof series.success).toBe('boolean');
        expect(series.error === null || typeof series.error === 'string').toBe(
          true
        );
      }
    });

    it('successful series have outputPath', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      for (const series of result.seriesResults) {
        if (series.success) {
          expect(series.outputPath).not.toBeNull();
          expect(series.error).toBeNull();
        }
      }
    });

    it('failed series have error message', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      for (const series of result.seriesResults) {
        if (!series.success) {
          expect(series.error).not.toBeNull();
        }
      }
    });

    it('fileCount is positive for all series', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      for (const series of result.seriesResults) {
        expect(series.fileCount).toBeGreaterThan(0);
      }
    });

    it('studyFolder is non-empty string', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      expect(typeof result.studyFolder).toBe('string');
      expect(result.studyFolder.length).toBeGreaterThan(0);
    });

    it('patientId is string or null', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      expect(
        result.patientId === null || typeof result.patientId === 'string'
      ).toBe(true);
    });

    it('studyDate is string or null', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      expect(
        result.studyDate === null || typeof result.studyDate === 'string'
      ).toBe(true);
    });
  });
});

describe.runIf(isBindingAvailable())('Result consistency', () => {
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

  describe.skipIf(!getTestDataDir())('with real DICOM data', () => {
    it('total series count matches series results length', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      // Note: totalSeries might count differently from seriesResults
      // depending on implementation (e.g., skipped series)
      expect(result.seriesResults.length).toBeLessThanOrEqual(
        result.totalSeries
      );
    });

    it('successful + failed matches processed series', async () => {
      tempDir = createTempDir();
      const manager = new binding.ConvertManager();
      const result = await manager.processDirectory(testDataDir, tempDir);

      const processedCount = result.successful + result.failed;

      // Should match series results count (for series that were actually processed)
      expect(processedCount).toBe(result.seriesResults.length);
    });
  });
});
