<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Normalizer;

/**
 * The legacy encodings that a CSV file may be in, by their names in the WHATWG Encoding Standard, which the browser takes too.
 * `conformance/vectors/csv-encodings.json` has the cases.
 *
 * @internal
 */
final readonly class CsvEncoding
{
    // Where iconv has another name for what the standard reads. mbstring lacks some of them, such as Windows-1250.
    private const array ICONV = [
        'ibm866' => null, 'iso-8859-2' => null, 'iso-8859-3' => null, 'iso-8859-4' => null, 'iso-8859-5' => null,
        'iso-8859-6' => null, 'iso-8859-7' => null, 'iso-8859-8' => null, 'iso-8859-8-i' => 'ISO-8859-8',
        'iso-8859-10' => null, 'iso-8859-13' => null, 'iso-8859-14' => null, 'iso-8859-15' => null, 'iso-8859-16' => null,
        'koi8-r' => null, 'koi8-u' => null, 'macintosh' => null, 'windows-874' => 'CP874', 'windows-1250' => null,
        'windows-1251' => null, 'windows-1252' => null, 'windows-1253' => null, 'windows-1254' => null,
        'windows-1255' => null, 'windows-1256' => null, 'windows-1257' => null, 'windows-1258' => null,
        'x-mac-cyrillic' => 'MACCYRILLIC', 'gbk' => 'GB18030', 'gb18030' => null, 'big5' => 'BIG5-HKSCS', 'euc-jp' => null,
        'shift_jis' => 'CP932', 'euc-kr' => 'CP949',
    ];

    public static function isKnown(string $name): bool
    {
        return array_key_exists($name, self::ICONV);
    }

    /** Null for bytes that the encoding has no character for. */
    public static function decode(string $name, string $bytes): ?string
    {
        // iconv's EUC-JP lacks the characters that Windows adds, such as ①, and the standard has them.
        if ($name === 'euc-jp' && mb_check_encoding($bytes, 'CP51932')) {
            return mb_convert_encoding($bytes, 'UTF-8', 'CP51932');
        }
        $text = @iconv(self::ICONV[$name] ?? $name, 'UTF-8', $bytes);
        if ($text === false) {
            return null;
        }

        // It writes a letter's tone mark apart from the letter, which not every iconv joins.
        $joined = $name === 'windows-1258' ? Normalizer::normalize($text) : $text;

        return is_string($joined) ? $joined : $text;
    }
}
