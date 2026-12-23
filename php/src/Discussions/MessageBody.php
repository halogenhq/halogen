<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\RichContent\ContentHtml;
use Halogen\RichContent\ContentRules;
use Illuminate\Support\Str;
use League\CommonMark\Environment\Environment;
use League\CommonMark\Extension\CommonMark\CommonMarkCoreExtension;
use League\CommonMark\Extension\Strikethrough\StrikethroughExtension;
use League\CommonMark\Extension\Table\TableExtension;
use League\CommonMark\Extension\TaskList\TaskListExtension;
use League\CommonMark\MarkdownConverter;

/**
 * The Markdown of a message.
 *
 * @internal
 */
final class MessageBody
{
    private const int EXCERPT = 140;

    private readonly MarkdownConverter $converter;

    private readonly ContentHtml $sanitizer;

    public function __construct()
    {
        // HTML shows as the text that the user typed.
        $environment = new Environment(['html_input' => 'escape', 'allow_unsafe_links' => false, 'max_nesting_level' => 100]);
        $environment->addExtension(new CommonMarkCoreExtension)->addExtension(new StrikethroughExtension)->addExtension(new TableExtension)->addExtension(new TaskListExtension);
        $this->converter = new MarkdownConverter($environment);
        $this->sanitizer = new ContentHtml(new ContentRules);
    }

    public function html(string $body): string
    {
        return $this->sanitizer->sanitize($this->converter->convert($body)->getContent());
    }

    public static function excerpt(string $body): string
    {
        return Str::limit(Str::squish($body), self::EXCERPT, '…');
    }
}
