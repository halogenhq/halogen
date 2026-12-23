<?php

declare(strict_types=1);

namespace Halogen\RichContent;

use League\CommonMark\Environment\Environment;
use League\CommonMark\Extension\CommonMark\CommonMarkCoreExtension;
use League\CommonMark\Extension\CommonMark\Node\Inline\Image;
use League\CommonMark\Extension\GithubFlavoredMarkdownExtension;
use League\CommonMark\Parser\MarkdownParser;

/**
 * The images that Markdown attaches: each by its upload's token, or by the URL of a file on the editor's disk.
 *
 * @internal
 */
final class ContentMarkdown
{
    // An upload's token is encrypted and in base64, which no URL and no file's name is.
    private const string TOKEN = '~^[A-Za-z0-9+/=]{64,}$~D';

    /**
     * @param  string  $base  What the URL of each of the disk's files starts with.
     * @return array<string, string> The token or the path of each image, by the URL that the text has.
     */
    public static function attachments(string $markdown, string $base): array
    {
        if (! str_contains($markdown, '](') && ! str_contains($markdown, ']:')) {
            return [];
        }
        $environment = new Environment(['max_nesting_level' => 100]);
        $environment->addExtension(new CommonMarkCoreExtension)->addExtension(new GithubFlavoredMarkdownExtension);
        $files = [];
        foreach ((new MarkdownParser($environment))->parse($markdown)->iterator() as $node) {
            $url = $node instanceof Image ? $node->getUrl() : '';
            if (preg_match(self::TOKEN, $url) === 1) {
                $files[$url] = $url;
            } elseif ($base !== '' && $url !== $base && str_starts_with($url, $base)) {
                $files[$url] = substr($url, strlen($base));
            }
        }

        return $files;
    }

    /**
     * @param  array<string|null>  $urls  By the URL that the text has. Null takes the image away.
     */
    public static function replace(string $markdown, array $urls): string
    {
        foreach (array_keys(array_filter($urls, is_null(...))) as $url) {
            $markdown = (string) preg_replace('~!\[[^\]]*\]\(<?'.preg_quote((string) $url, '~').'>?[^)]*\)~', '', $markdown);
        }

        return strtr($markdown, array_map(strval(...), $urls));
    }
}
