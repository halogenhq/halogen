<?php

declare(strict_types=1);

use Halogen\Tests\Contract\Contract;

// The builders' own suite comes with the core fields and columns (T78.6). Until then no corpus file is built.
it('lists each corpus file that the builders do not build', function () {
    $path = Contract::root().'/conformance/parity/known-missing.json';
    $missing = collect((array) data_get(json_decode((string) file_get_contents($path), true, flags: JSON_THROW_ON_ERROR), 'missing'))
        ->where('language', 'php')->pluck('file')->sort()->values()->all();
    $files = collect((array) glob(Contract::root().'/conformance/corpus/v1/*.json'))
        ->map(fn (mixed $file): string => basename((string) $file, '.json'))->sort()->values()->all();

    expect($missing)->toBe($files);
});
