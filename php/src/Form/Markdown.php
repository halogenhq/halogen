<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\RichContent\ContentHtml;
use Halogen\RichContent\ContentRules;
use League\CommonMark\Environment\Environment;
use League\CommonMark\Extension\CommonMark\CommonMarkCoreExtension;
use League\CommonMark\Extension\Strikethrough\StrikethroughExtension;
use League\CommonMark\MarkdownConverter;

/** A hint, a helper text or a slot in CommonMark, with strikethrough. It keeps the HTML that a rich editor may write, and no unsafe link. */
final readonly class Markdown
{
    private function __construct(private string $source) {}

    public static function make(string $source): self
    {
        return new self($source);
    }

    /** @internal A single paragraph reads as a line, without its `<p>`. */
    public function toHtml(): string
    {
        $html = trim(self::converter()->convert($this->source)->getContent());
        $html = preg_match('#^<p>((?:(?!<p>).)*)</p>$#sD', $html, $line) === 1 ? $line[1] : $html;

        // The sanitizer keeps what a rich editor may write, of the HTML in the source too.
        return (new ContentHtml(new ContentRules))->sanitize($html);
    }

    // One for the process: an environment's parsers hold it, so PHP would keep each text's own until it looks for cycles.
    private static function converter(): MarkdownConverter
    {
        /** @var MarkdownConverter $converter */
        static $converter = new MarkdownConverter(
            (new Environment(['max_nesting_level' => 100]))->addExtension(new CommonMarkCoreExtension)->addExtension(new StrikethroughExtension),
        );

        return $converter;
    }
}
