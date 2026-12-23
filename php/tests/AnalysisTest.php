<?php

declare(strict_types=1);

use Symfony\Component\Process\Process;

it('refuses each wrong column, relation and type at the line that names it', function () {
    $root = dirname(__DIR__);
    $process = new Process([PHP_BINARY, 'vendor/bin/phpstan', 'analyse', '--configuration=tests/Fixtures/Faults/phpstan.neon', '--error-format=json', '--no-progress'], $root, timeout: 300);
    $process->run();
    /** @var array{files: array<string, array{messages: list<array{line: int, message: string, identifier: string}>}>} $report */
    $report = json_decode($process->getOutput(), true, flags: JSON_THROW_ON_ERROR);
    $messages = array_merge(...array_column($report['files'], 'messages'));

    expect(array_map(fn (array $message) => [$message['line'], $message['identifier'], preg_match('/::\$(\w+)\.$/', $message['message'], $name) === 1 ? $name[1] : null], $messages))->toBe([
        [28, 'property.notFound', 'titel'],
        [29, 'argument.type', null],
        [30, 'argument.type', null],
        [31, 'argument.type', null],
        [32, 'property.notFound', 'nmae'],
        [33, 'property.notFound', 'exists'],
        [41, 'property.notFound', 'comments_count'],
        [42, 'property.notFound', 'writer'],
        [44, 'argument.type', null],
        [54, 'property.notFound', 'sub_title'],
        [59, 'return.type', null],
    ]);
});
