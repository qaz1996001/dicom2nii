import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    // Global test configuration
    globals: true,

    // Test file patterns
    include: ['tests/node/**/*.test.js', 'tests/node/**/*.spec.js'],

    // Exclude patterns
    exclude: ['**/node_modules/**', '**/dist/**'],

    // Test environment
    environment: 'node',

    // Coverage configuration
    coverage: {
      provider: 'v8',
      reporter: ['text', 'html', 'lcov'],
      reportsDirectory: './coverage',
      include: ['index.js'],
      exclude: ['tests/**', 'node_modules/**'],
    },

    // Timeout for async tests (in milliseconds)
    testTimeout: 30000,

    // Hook timeout
    hookTimeout: 10000,

    // Retry failed tests
    retry: 0,

    // Reporter configuration
    reporters: ['verbose'],

    // Pool options for parallel execution
    pool: 'threads',
    poolOptions: {
      threads: {
        singleThread: true, // Native bindings may not be thread-safe
      },
    },

    // Globals setup
    setupFiles: ['./tests/node/setup.js'],
  },
});
