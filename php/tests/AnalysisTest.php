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
        [22, 'argument.type', null],
        [25, 'argument.type', null],
        [26, 'property.notFound', 'author'],
        [30, 'property.notFound', 'titel'],
        [32, 'argument.type', null],
        [33, 'argument.type', null],
        [34, 'property.notFound', 'nmae'],
        [35, 'property.notFound', 'exists'],
        [43, 'property.notFound', 'comments_count'],
        [44, 'property.notFound', 'writer'],
        [46, 'argument.type', null],
        [49, 'argument.type', null],
        [50, 'argument.type', null],
        [52, 'argument.type', null],
        [55, 'property.notFound', 'rank'],
        [64, 'property.notFound', 'sub_title'],
        [69, 'return.type', null],
        [33, 'property.notFound', 'titel'],
        [34, 'argument.type', null],
        [36, 'argument.type', null],
        [37, 'argument.type', null],
        [42, 'property.notFound', 'titel'],
        [42, 'property.notFound', 'titel'],
        [38, 'property.notFound', 'titel'],
        [22, 'property.notFound', 'table'],
    ]);
});
