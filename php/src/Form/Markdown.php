<?php

declare(strict_types=1);

namespace Halogen\Form;

use League\CommonMark\Environment\Environment;
use League\CommonMark\Extension\CommonMark\CommonMarkCoreExtension;
use League\CommonMark\Extension\CommonMark\Node\Inline\Link;
use League\CommonMark\Extension\DefaultAttributes\DefaultAttributesExtension;
use League\CommonMark\Extension\Strikethrough\StrikethroughExtension;
use League\CommonMark\MarkdownConverter;
use League\CommonMark\Util\RegexHelper;

/** A hint, a helper text or a slot in CommonMark, with strikethrough. It keeps no HTML of its own and no unsafe link. */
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
        $environment = new Environment([
            'html_input' => 'strip',
            'allow_unsafe_links' => false,
            'max_nesting_level' => 100,
            // The link's own renderer adds its URL last, and the contract has it first.
            'default_attributes' => [Link::class => [
                'href' => fn (Link $link): ?string => RegexHelper::isLinkPotentiallyUnsafe($link->getUrl()) ? null : $link->getUrl(),
                'rel' => 'noopener noreferrer nofollow',
            ]],
        ]);
        $environment->addExtension(new CommonMarkCoreExtension)
            ->addExtension(new StrikethroughExtension)
            ->addExtension(new DefaultAttributesExtension);
        $html = trim((new MarkdownConverter($environment))->convert($this->source)->getContent());

        return preg_match('#^<p>((?:(?!<p>).)*)</p>$#sD', $html, $line) === 1 ? $line[1] : $html;
    }
}
