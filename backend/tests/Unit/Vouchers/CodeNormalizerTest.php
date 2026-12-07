<?php

use App\Vouchers\CodeNormalizer;

it('normalizes a typed code into its lookup key', function (string $typed, string $expected) {
    expect(CodeNormalizer::normalize($typed))->toBe($expected);
})->with([
    'already normalized' => ['FECHO', 'FECHO'],
    'lowercase' => ['fechopair', 'FECHOPAIR'],
    'precomposed accent' => ['FÉCHO', 'FECHO'],
    'lowercase accent' => ['fécho', 'FECHO'],
    'decomposed accent (e + U+0301)' => ["Fe\u{0301}cho", 'FECHO'],
    'surrounding whitespace' => ["  fécho \t\n", 'FECHO'],
    'ligature' => ['Œuvre', 'OEUVRE'],
    'separators kept' => ['ça-va_1', 'CA-VA_1'],
]);

it('keeps inner whitespace, which is part of the code', function () {
    expect(CodeNormalizer::normalize('fé cho'))->toBe('FE CHO');
});
