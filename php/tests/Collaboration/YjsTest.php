<?php

declare(strict_types=1);

use Halogen\Collaboration\Yjs\BlockId;
use Halogen\Collaboration\Yjs\Images;
use Halogen\Collaboration\Yjs\InvalidUpdate;
use Halogen\Collaboration\Yjs\Nesting;
use Halogen\Collaboration\Yjs\Update;

/** @return array{updates: list<string>, before: string, vector: string, merged: string, diff: string, image: string} What Yjs 13.6.33 wrote of an article that two people edit at once. */
function yjs(): array
{
    /** @var array{updates: list<string>, before: string, vector: string, merged: string, diff: string, image: string} $written */
    $written = json_decode((string) file_get_contents(__DIR__.'/yjs.json'), true);

    return $written;
}

function update(string $encoded): Update
{
    return Update::decode((string) base64_decode($encoded, true));
}

function varint(int $value): string
{
    return $value > 0x7F ? chr(0x80 | ($value & 0x7F)).varint($value >> 7) : chr($value);
}

/** An update that nests an element per level, from the clock on. */
function nestedElements(int $from, int $depth, string ...$beside): string
{
    $update = varint(1).varint($depth + count($beside)).varint(7).varint($from);
    for ($clock = $from; $clock < $from + $depth; $clock++) {
        $update .= chr(7).($clock === 0 ? "\1\7default" : "\0\7".varint($clock - 1))."\3\1p";
    }

    return $update.implode('', $beside)."\0";
}

function nestedValue(int $depth): string
{
    return "\1\1\7\0\10\1\7default\1".str_repeat("\165\1", $depth - 1)."\176\0";
}

/** @param list<Update> $updates */
function merged(array $updates): Update
{
    $state = Update::decode("\0\0");
    foreach ($updates as $update) {
        $state = $state->merge($update);
    }

    return $state;
}

it('merges updates as Yjs does, in any order and more than once', function () {
    $updates = array_map(update(...), yjs()['updates']);
    $merged = merged($updates);
    $backwards = merged(array_reverse([...$updates, $updates[0], $updates[3]]));

    expect(base64_encode($merged->encode()))->toBe(base64_encode(update(yjs()['merged'])->encode()))
        ->and(base64_encode($backwards->encode()))->toBe(base64_encode($merged->encode()));
});

it('sends a browser what it lacks', function () {
    $state = update(yjs()['merged']);

    expect(base64_encode($state->since(Update::vector((string) base64_decode(yjs()['vector'], true)))->encode()))->toBe(base64_encode(update(yjs()['diff'])->encode()))
        ->and($state->since([])->encode())->toBe($state->encode());
});

it('keeps an update that arrives before the ones it follows', function () {
    [$first, $second, $third] = array_map(update(...), array_slice(yjs()['updates'], 0, 3));
    $early = Update::decode($first->merge($third)->encode());

    expect($early->clients[11])->toHaveCount(count($first->clients[11]) + 2)
        ->and($early->merge($second)->encode())->toBe($first->merge($second)->merge($third)->encode());
});

it('splits a text where a browser has half of it', function () {
    $text = update(yjs()['updates'][4]);

    // The emoji is two units, and Yjs writes half of one as a replacement character.
    expect($text->since([42 => 2])->encode())->toEndWith("\4\u{FFFD} \0")
        ->and($text->since([42 => 3])->encode())->toEndWith("\1 \0")
        ->and($text->since([42 => 4])->encode())->toBe("\0\0");
});

it('puts a stored file in the place of the token that the image holds now', function () {
    $state = update(yjs()['merged']);
    $settled = Images::settle($state, ['from-z' => ['posts/a.png', '/storage/posts/a.png'], 'from-a' => ['posts/b.png', null]]) ?? throw new Exception;
    $both = Update::decode($state->merge($settled)->encode());

    expect($settled->encode())->toContain('posts/a.png', '/storage/posts/a.png')
        ->and($settled->encode())->not->toContain('posts/b.png')
        ->and(Images::settle($both, ['from-z' => ['posts/a.png', null]]))->toBeNull();

    $private = Images::settle($both, ['posts/a.png' => ['posts/c.png', null]]) ?? throw new Exception;
    expect($private->clients)->each->toHaveCount(1)
        ->and($private->deleted)->toHaveCount(1);
});

it('replaces the preview that an image shows after two people set one at once', function () {
    // The client 11 set the preview three times. 42 set it once, after the first, and every browser shows that one.
    $settled = Images::settle(update(yjs()['image']), ['token-0' => ['posts/a.png', '/storage/posts/a.png']]) ?? throw new Exception;
    [, $src] = array_first($settled->clients) ?? throw new Exception;

    expect($src->origin)->toEqual(new BlockId(42, 0))
        ->and($settled->deleted)->toBe([11 => [[1, 1]], 42 => [[0, 1]]]);
});

it('settles no image that holds another token, or that was deleted', function (string $token) {
    expect(Images::settle(update(yjs()['merged']), [$token => ['posts/a.png', null]]))->toBeNull();
})->with(['first', 'from-a', 'gone', 'elsewhere']);

it('nests a document as deep as an editor\'s', function (string $update, bool $isBounded) {
    expect(Nesting::isBounded(Update::decode($update)))->toBe($isBounded);
})->with([
    'an empty update' => ["\0\0", true],
    'an article' => [fn (): string => (string) base64_decode(yjs()['merged'], true), true],
    '100 elements' => [fn (): string => nestedElements(0, 100), true],
    '101 elements' => [fn (): string => nestedElements(0, 101), false],
    '50,000 elements' => [fn (): string => nestedElements(0, 50_000), false],
    'a neighbour of the hundredth' => [fn (): string => nestedElements(0, 100, "\x87\7\x63\6"), true],
    'a child of that neighbour' => [fn (): string => nestedElements(0, 100, "\x87\7\x63\6", "\7\0\7\x64\6"), false],
    'an attribute of the hundredth' => [fn (): string => nestedElements(0, 100, "\x24\0\7\x63\1x\1y"), true],
    'elements that place each other' => ["\1\2\7\0\x87\7\1\6\x87\7\0\6\0", false],
]);

it('counts the depth of an update over the draft that it joins', function () {
    $upper = Update::decode(nestedElements(0, 60));
    $lower = Update::decode(nestedElements(60, 60));

    expect(Nesting::isBounded($lower))->toBeTrue()
        ->and(Nesting::isBounded($upper->merge($lower)))->toBeFalse();
});

it('refuses what a browser couldn\'t read', function (string $update) {
    expect(fn () => Update::decode($update))->toThrow(InvalidUpdate::class);
})->with([
    'no bytes' => '',
    'text' => 'not an update',
    'an update that ends before its block' => "\1\xC8\1\7\0",
    'bytes after it' => "\0\0\0",
    'a client twice' => "\2\1\7\0\0\1\1\7\1\0\1\0",
    'a clock past 32 bits' => "\1\1\7\0\0\xFF\xFF\xFF\xFF\x7F\0",
    'an integer that JavaScript has not' => "\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\1",
    'an unknown block' => "\1\1\7\0\13\1\1a\0",
    'an unknown type' => "\1\1\7\0\7\1\1a\11\0",
    'a text that isn\'t UTF-8' => "\1\1\7\0\4\1\1a\1\xFF\0",
    'a format that isn\'t JSON' => "\1\1\7\0\6\1\1a\4bold\1{\0",
    'a value nested too deep' => [fn (): string => nestedValue(102)],
    'a value nested past any stack' => [fn (): string => nestedValue(100_000)],
]);

it('refuses a state vector that isn\'t one', function () {
    expect(fn () => Update::vector("\2\1\1"))->toThrow(InvalidUpdate::class)
        ->and(Update::decode(nestedValue(101))->clients[7])->toHaveCount(1);
});
