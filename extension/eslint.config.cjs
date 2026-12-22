const parser = require('@typescript-eslint/parser')

module.exports = [{
    files: ['src/**/*.ts'],
    languageOptions: { parser },
    rules: {
        'no-dupe-else-if': 'error',
        'no-duplicate-case': 'error',
        'no-self-compare': 'error',
        'no-fallthrough': 'error',
        'no-unreachable': 'error',
        'no-unsafe-finally': 'error',
        'use-isnan': 'error'
    }
}]
