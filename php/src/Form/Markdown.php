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
        // The sanitizer keeps what a rich editor may write, of the HTML in the source too.
        $environment = new Environment(['max_nesting_level' => 100]);
        $environment->addExtension(new CommonMarkCoreExtension)->addExtension(new StrikethroughExtension);
        $html = trim((new MarkdownConverter($environment))->convert($this->source)->getContent());
        $html = preg_match('#^<p>((?:(?!<p>).)*)</p>$#sD', $html, $line) === 1 ? $line[1] : $html;

        return (new ContentHtml(new ContentRules))->sanitize($html);
    }
}
