/**
 * Node.js tests for dicom2nii native module
 *
 * These tests verify the NAPI-RS bindings work correctly.
 * Run with: node tests/test_node.js
 */

'use strict';

// Test helper
function test(name, fn) {
    try {
        fn();
        console.log(`✓ ${name}`);
        return true;
    } catch (e) {
        console.log(`✗ ${name}`);
        console.log(`  Error: ${e.message}`);
        return false;
    }
}

function assert(condition, message) {
    if (!condition) {
        throw new Error(message || 'Assertion failed');
    }
}

function assertEqual(actual, expected, message) {
    if (actual !== expected) {
        throw new Error(message || `Expected ${expected}, got ${actual}`);
    }
}

// Run tests
async function runTests() {
    let passed = 0;
    let failed = 0;

    console.log('\nDICOM2NII Node.js Module Tests\n');
    console.log('=' .repeat(50) + '\n');

    // Test 1: Module loading
    let binding;
    if (test('Module can be loaded', () => {
        binding = require('../index.js');
        assert(binding !== null && binding !== undefined);
    })) {
        passed++;
    } else {
        failed++;
        console.log('\nCannot continue tests - module failed to load\n');
        return { passed, failed };
    }

    // Test 2: getVersion exists
    if (test('getVersion function exists', () => {
        assert(typeof binding.getVersion === 'function');
    })) {
        passed++;
    } else {
        failed++;
    }

    // Test 3: getVersion returns string
    if (test('getVersion returns a version string', () => {
        const version = binding.getVersion();
        assert(typeof version === 'string');
        assert(version.length > 0);
        console.log(`  Version: ${version}`);
    })) {
        passed++;
    } else {
        failed++;
    }

    // Test 4: ConvertManager class exists
    if (test('ConvertManager class exists', () => {
        assert(typeof binding.ConvertManager === 'function');
    })) {
        passed++;
    } else {
        failed++;
    }

    // Test 5: ConvertManager can be instantiated
    if (test('ConvertManager can be instantiated', () => {
        const manager = new binding.ConvertManager();
        assert(manager !== null);
    })) {
        passed++;
    } else {
        failed++;
    }

    // Test 6: ConvertManager has strategyCount method
    if (test('ConvertManager.strategyCount() works', () => {
        const manager = new binding.ConvertManager();
        const count = manager.strategyCount();
        assert(typeof count === 'number');
        assert(count > 0, 'Expected at least 1 strategy');
        console.log(`  Strategy count: ${count}`);
    })) {
        passed++;
    } else {
        failed++;
    }

    // Test 7: dicomMetadataFromFile exists
    if (test('dicomMetadataFromFile function exists', () => {
        assert(typeof binding.dicomMetadataFromFile === 'function');
    })) {
        passed++;
    } else {
        failed++;
    }

    // Test 8: convertDirectory exists
    if (test('convertDirectory function exists', () => {
        assert(typeof binding.convertDirectory === 'function');
    })) {
        passed++;
    } else {
        failed++;
    }

    // Test 9: dicomMetadataFromFile handles invalid file
    if (test('dicomMetadataFromFile throws for non-existent file', () => {
        let threw = false;
        try {
            binding.dicomMetadataFromFile('/nonexistent/file.dcm');
        } catch (e) {
            threw = true;
        }
        assert(threw, 'Expected function to throw for non-existent file');
    })) {
        passed++;
    } else {
        failed++;
    }

    // Test 10: ConvertManager.identifySeries exists
    if (test('ConvertManager.identifySeries method exists', () => {
        const manager = new binding.ConvertManager();
        assert(typeof manager.identifySeries === 'function');
    })) {
        passed++;
    } else {
        failed++;
    }

    // Test 11: ConvertManager.processDirectory exists
    if (test('ConvertManager.processDirectory method exists', () => {
        const manager = new binding.ConvertManager();
        assert(typeof manager.processDirectory === 'function');
    })) {
        passed++;
    } else {
        failed++;
    }

    // Print summary
    console.log('\n' + '='.repeat(50));
    console.log(`\nTest Results: ${passed} passed, ${failed} failed\n`);

    return { passed, failed };
}

// Run tests and exit with appropriate code
runTests()
    .then(({ passed, failed }) => {
        process.exit(failed > 0 ? 1 : 0);
    })
    .catch(err => {
        console.error('Test runner error:', err);
        process.exit(1);
    });
