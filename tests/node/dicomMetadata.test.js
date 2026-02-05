/**
 * Tests for DicomMetadata class
 *
 * Tests the JsDicomMetadata NAPI-RS bindings.
 */

import { describe, it, expect, beforeAll, beforeEach } from 'vitest';
import {
  getBinding,
  isBindingAvailable,
  findTestDicomFile,
} from './setup.js';

describe('DicomMetadata', () => {
  let binding;

  beforeAll(() => {
    binding = getBinding();
  });

  describe.runIf(isBindingAvailable())('dicomMetadataFromFile', () => {
    it('exists and is a function', () => {
      expect(typeof binding.dicomMetadataFromFile).toBe('function');
    });

    it('throws for non-existent file', () => {
      expect(() => {
        binding.dicomMetadataFromFile('/nonexistent/file.dcm');
      }).toThrow();
    });

    it('throws for empty path', () => {
      expect(() => {
        binding.dicomMetadataFromFile('');
      }).toThrow();
    });

    it('throws for invalid path characters', () => {
      expect(() => {
        binding.dicomMetadataFromFile('\x00invalid');
      }).toThrow();
    });
  });

  describe.runIf(isBindingAvailable())('metadata attributes', () => {
    // These tests would need actual DICOM data
    it.todo('patientId is string or null');
    it.todo('studyDate is string or null');
    it.todo('modality is string or null');
    it.todo('seriesDescription is string or null');
    it.todo('repetitionTime is number or null');
    it.todo('echoTime is number or null');
    it.todo('imageType is array');
  });

  describe.runIf(isBindingAvailable())('getContrast method', () => {
    it.todo('returns "CE" or "NE"');
    it.todo('returns "CE" when contrast_agent is set');
    it.todo('returns "CE" when series_description contains +C');
    it.todo('returns "NE" when no contrast indicators');
  });

  describe.runIf(isBindingAvailable())('generateStudyFolder method', () => {
    it.todo('returns non-empty string');
    it.todo('contains no filesystem-unsafe characters');
    it.todo('follows expected format');
  });

  describe.runIf(isBindingAvailable())('getOrientation method', () => {
    it.todo('returns AXI, SAG, COR, or null');
    it.todo('returns with "r" suffix for reformatted');
    it.todo('returns null when no orientation data');
  });

  describe.runIf(isBindingAvailable())('isOriginal method', () => {
    it.todo('returns boolean');
    it.todo('returns true when first imageType is ORIGINAL');
    it.todo('returns false when first imageType is DERIVED');
  });

  describe.runIf(isBindingAvailable())('isDerived method', () => {
    it.todo('returns boolean');
    it.todo('returns true when first imageType is DERIVED');
    it.todo('returns false when first imageType is ORIGINAL');
  });

  describe.runIf(isBindingAvailable())('isReformatted method', () => {
    it.todo('returns boolean');
    it.todo('returns true when imageType contains REFORMATTED');
    it.todo('returns false when imageType does not contain REFORMATTED');
  });

  describe.runIf(isBindingAvailable())('isT1Flair method', () => {
    it.todo('returns boolean');
    it.todo('returns true when TR < 3000 and TE < 30');
    it.todo('returns false when TR >= 3000');
    it.todo('returns false when TE >= 30');
    it.todo('returns false when TR or TE is null');
  });

  describe.runIf(isBindingAvailable())('isT2Flair method', () => {
    it.todo('returns boolean');
    it.todo('returns true when TE >= 80 and inversionTime exists');
    it.todo('returns false when TE < 80');
    it.todo('returns false when inversionTime is null');
  });

  describe.runIf(isBindingAvailable())('isBravo method', () => {
    it.todo('returns boolean');
    it.todo('returns true for BRAVO sequence');
    it.todo('returns true for FSPGR sequence');
    it.todo('returns true for EFGRE3D sequence');
    it.todo('returns false for other sequences');
    it.todo('returns false when pulseSequenceName is null');
  });

  describe.runIf(isBindingAvailable())('isCube method', () => {
    it.todo('returns boolean');
    it.todo('returns true for CUBE sequence');
    it.todo('returns false for non-CUBE sequences');
    it.todo('returns false when pulseSequenceName is null');
  });
});

describe.runIf(isBindingAvailable())('DicomMetadata with test data', () => {
  let binding;
  let testFile;

  beforeAll(() => {
    binding = getBinding();
    testFile = findTestDicomFile();
  });

  describe.skipIf(!findTestDicomFile())('with real DICOM file', () => {
    let metadata;

    beforeEach(() => {
      metadata = binding.dicomMetadataFromFile(testFile);
    });

    it('reads metadata successfully', () => {
      expect(metadata).toBeDefined();
    });

    it('patientId is string or null', () => {
      expect(metadata.patientId === null || typeof metadata.patientId === 'string').toBe(true);
    });

    it('modality is string or null', () => {
      expect(metadata.modality === null || typeof metadata.modality === 'string').toBe(true);
    });

    it('imageType is an array', () => {
      expect(Array.isArray(metadata.imageType)).toBe(true);
    });

    it('getContrast returns CE or NE', () => {
      const contrast = metadata.getContrast();
      expect(['CE', 'NE']).toContain(contrast);
    });

    it('generateStudyFolder returns non-empty string', () => {
      const folder = metadata.generateStudyFolder();
      expect(typeof folder).toBe('string');
      expect(folder.length).toBeGreaterThan(0);
    });

    it('generateStudyFolder contains underscores', () => {
      const folder = metadata.generateStudyFolder();
      expect(folder).toContain('_');
    });

    it('isOriginal returns boolean', () => {
      expect(typeof metadata.isOriginal()).toBe('boolean');
    });

    it('isDerived returns boolean', () => {
      expect(typeof metadata.isDerived()).toBe('boolean');
    });

    it('isReformatted returns boolean', () => {
      expect(typeof metadata.isReformatted()).toBe('boolean');
    });

    it('isT1Flair returns boolean', () => {
      expect(typeof metadata.isT1Flair()).toBe('boolean');
    });

    it('isT2Flair returns boolean', () => {
      expect(typeof metadata.isT2Flair()).toBe('boolean');
    });

    it('isBravo returns boolean', () => {
      expect(typeof metadata.isBravo()).toBe('boolean');
    });

    it('isCube returns boolean', () => {
      expect(typeof metadata.isCube()).toBe('boolean');
    });

    it('getOrientation returns string or null', () => {
      const orientation = metadata.getOrientation();
      expect(orientation === null || typeof orientation === 'string').toBe(true);
      if (orientation !== null) {
        expect(['AXI', 'SAG', 'COR', 'AXIr', 'SAGr', 'CORr']).toContain(orientation);
      }
    });
  });
});
