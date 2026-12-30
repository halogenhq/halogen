<?php

declare(strict_types=1);

use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class WordsTest extends TestCase
{
    /** @return iterable<string, array{string}> */
    public static function plugins(): iterable
    {
        foreach (glob(__DIR__.'/*/php/lang/vi.json') ?: [] as $words) {
            yield basename(dirname($words, 3)) => [$words];
        }
    }

    #[DataProvider('plugins')]
    public function test_every_text_has_its_vietnamese(string $words): void
    {
        $texts = [];
        foreach (glob(dirname($words, 2).'/src/*.php') ?: [] as $file) {
            preg_match_all('/(?:__|trans_choice|trans\(\)->string)\((?|\'((?:[^\'\\\\]|\\\\.)*)\'|"((?:[^"\\\\]|\\\\.)*)")/', (string) file_get_contents($file), $found);
            $texts = [...$texts, ...array_map(stripslashes(...), $found[1])];
        }

        $this->assertNotSame([], $texts);
        $this->assertSame([], array_values(array_diff($texts, array_keys((array) json_decode((string) file_get_contents($words), true)))));
    }
}
