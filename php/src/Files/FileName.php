<?php

declare(strict_types=1);

namespace Halogen\Files;

use Illuminate\Http\File;
use Illuminate\Support\Str;

/**
 * The names that a file goes by: the uploader's own, which only its reader sees, and the one on the disk.
 *
 * @internal
 */
final class FileName
{
    private const int RANDOM = 40;

    // What a web server runs, or serves as a page of its origin's. A public disk's files are under the application's.
    private const array ACTIVE = [
        'asp', 'aspx', 'atom', 'cgi', 'config', 'htaccess', 'htm', 'html', 'js', 'jsp', 'mht', 'mhtml', 'mjs', 'phar', 'php', 'php3', 'php4', 'php5', 'php7',
        'php8', 'phps', 'pht', 'phtml', 'rdf', 'rss', 'shtml', 'svg', 'svgz', 'swf', 'xht', 'xhtml', 'xml', 'xsl', 'xslt',
    ];

    // An XML document of any kind may hold a script of XHTML's.
    private const string ACTIVE_TYPE = '~[/+]xml$|html|javascript|ecmascript|php~';

    /** A name without a path, a line break or a mark that turns the text around it. */
    public static function clean(string $name): string
    {
        $name = Str::afterLast(strtr(mb_scrub($name, 'UTF-8'), '\\', '/'), '/');
        $name = trim((string) preg_replace('/[\p{Cc}\x{200E}\x{200F}\x{2028}-\x{202E}\x{2066}-\x{2069}]+/u', '', $name));

        return in_array($name, ['', '.', '..'], true) ? 'file' : mb_strcut($name, 0, 200, 'UTF-8');
    }

    /** Everything but a letter, a digit and `-._~` is encoded, so no name ends the header or adds another. */
    public static function disposition(string $kind, string $name): string
    {
        return "{$kind}; filename*=UTF-8''".rawurlencode(self::clean($name));
    }

    /** A name of the file's own under the directory. The content gives the extension, or nothing that a server runs. */
    public static function stored(string $directory, File $file, ?string $named): string
    {
        $extension = $file->guessExtension();
        $isSafe = $extension !== null && ! in_array($extension, self::ACTIVE, true) && preg_match(self::ACTIVE_TYPE, (string) $file->getMimeType()) !== 1;
        $name = $named === null
            ? Str::random(self::RANDOM).'.'.($isSafe ? $extension : 'bin')
            : Str::random(self::RANDOM).'/'.self::inert(self::clean($named), $isSafe);

        return trim("{$directory}/{$name}", '/');
    }

    /** Whether a save stored the file, rather than the host or a path that reached the column another way. */
    public static function isStored(string $directory, string $path): bool
    {
        return preg_match('#^'.preg_quote($directory === '' ? '' : "{$directory}/", '#').'[A-Za-z0-9]{'.self::RANDOM.'}(\.[A-Za-z0-9]+|/[^/]+)?$#D', $path) === 1;
    }

    /** The random part of a stored file's path, which no other file has. */
    public static function token(string $directory, string $path): string
    {
        return substr($path, $directory === '' ? 0 : strlen($directory) + 1, self::RANDOM);
    }

    private static function inert(string $name, bool $isSafe): string
    {
        $name = ltrim($name, '.');
        $name = $name === '' ? 'file' : $name;
        if (array_intersect(array_slice(explode('.', strtolower($name)), 1), self::ACTIVE) !== []) {
            // A web server may act on an extension before the last one too.
            return str_replace('.', '-', $name).'.bin';
        }

        return $isSafe ? $name : "{$name}.bin";
    }
}
