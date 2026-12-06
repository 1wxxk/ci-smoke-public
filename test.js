const {test} = require('node:test'); const assert = require('node:assert/strict'); const {label}=require('./app');
test('label',()=>assert.ok(label(2).includes('2')));
