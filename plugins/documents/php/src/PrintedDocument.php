<?php

declare(strict_types=1);

namespace Halogen\Documents;

/**
 * A document's file, and the name that it opens and downloads under.
 *
 * @internal
 */
final readonly class PrintedDocument
{
    // What the name's column holds, with room for the extension.
    private const int LENGTH = 180;

    public function __construct(public string $name, public string $contents) {}

    /** The name with its extension, as a file system and a download's header take it. */
    public static function fileName(string $name): string
    {
        $safe = (string) preg_replace(['/[\/\\\\:*?"<>|]/u', '/\p{Cc}/u'], ['-', ' '], (string) preg_replace('/\.pdf$/D', '', $name));

        return trim(mb_substr($safe, 0, self::LENGTH)).'.pdf';
    }
}
