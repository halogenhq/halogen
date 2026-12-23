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
        [35, 'property.notFound', 'summary'],
        [38, 'property.notFound', 'headline'],
        [43, 'argument.type', null],
        [46, 'argument.type', null],
        [54, 'property.notFound', 'nickname'],
        [55, 'property.notFound', 'stage'],
        [29, 'property.notFound', 'titel'],
        [30, 'argument.type', null],
        [31, 'argument.type', null],
        [32, 'argument.type', null],
        [33, 'property.notFound', 'nmae'],
        [34, 'property.notFound', 'exists'],
        [42, 'property.notFound', 'comments_count'],
        [43, 'property.notFound', 'writer'],
        [45, 'argument.type', null],
        [48, 'argument.type', null],
        [49, 'argument.type', null],
        [51, 'argument.type', null],
        [54, 'property.notFound', 'rank'],
        [63, 'property.notFound', 'sub_title'],
        [33, 'property.notFound', 'titel'],
        [34, 'argument.type', null],
        [36, 'argument.type', null],
        [37, 'argument.type', null],
        [42, 'property.notFound', 'titel'],
        [42, 'property.notFound', 'titel'],
    ]);
});
