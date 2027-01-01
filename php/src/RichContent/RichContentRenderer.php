<?php

declare(strict_types=1);

namespace Halogen\RichContent;

use Closure;
use Halogen\Files\FileStorage;
use Halogen\Files\FileVisibility;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Support\HtmlString;

/**
 * Turns the content that a rich editor stored into the HTML of a page. It sanitizes the content again, so a page may
 * show what an import wrote too. Declare here what the editor declares:
 *
 *     RichContentRenderer::make()->customBlocks(MeetupCard::class)->toHtml($post->content)
 */
final class RichContentRenderer
{
    private const int LIFETIME_MINUTES = 30;

    /** @var array<string, class-string<CustomBlock>> */
    private array $blocks = [];

    /** @var list<RichContentExtension> */
    private array $extensions = [];

    /** @var list<TextColor> */
    private array $colors;

    /** @var list<string> */
    private array $schemes = [];

    /** @var (Closure(string): (string|Htmlable|null))|null */
    private ?Closure $mergeTags = null;

    private FileStorage $storage;

    private function __construct()
    {
        $this->colors = TextColor::defaults();
        $this->storage = new FileStorage;
    }

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<CustomBlock> ...$blocks */
    public function customBlocks(string ...$blocks): self
    {
        foreach ($blocks as $block) {
            $this->blocks[$block::id()] = $block;
        }

        return $this;
    }

    public function extensions(RichContentExtension ...$extensions): self
    {
        $this->extensions = [...$this->extensions, ...array_values($extensions)];

        return $this;
    }

    public function textColors(TextColor ...$colors): self
    {
        $this->colors = array_values($colors);

        return $this;
    }

    public function linkProtocols(string ...$protocols): self
    {
        $this->schemes = [...$this->schemes, ...array_values($protocols)];

        return $this;
    }

    /**
     * Gives each merge tag its value: text, which the page escapes, or trusted HTML, such as a view. `null` leaves the
     * tag's name.
     *
     * @param  Closure(string): (string|Htmlable|null)  $value
     */
    public function mergeTagsUsing(Closure $value): self
    {
        $this->mergeTags = $value;

        return $this;
    }

    /** The disk of the attached images. A private one's get signed URLs that last 30 minutes. */
    public function fileAttachmentsDisk(string $disk): self
    {
        $this->storage = $this->storage->onDisk($disk);

        return $this;
    }

    public function fileAttachmentsVisibility(FileVisibility $visibility): self
    {
        $this->storage = $this->storage->visible($visibility);

        return $this;
    }

    /** @param string|array<array-key, mixed>|null $content HTML, or a JSON document. */
    public function toHtml(string|array|null $content): HtmlString
    {
        return new HtmlString($this->render($content, $this->url(...)));
    }

    /**
     * @internal
     *
     * @param  string|array<array-key, mixed>|null  $content
     * @param  Closure(string): (string|null)  $url  Of an attached image that the content gives none. Null takes it away.
     */
    public function render(string|array|null $content, Closure $url): string
    {
        $rules = new ContentRules(
            blocks: $this->blocks,
            hasMentions: true,
            mergeTags: null,
            colors: array_map(fn (TextColor $color): string => $color->name, $this->colors),
            schemes: array_values(array_filter($this->schemes, fn (string $scheme): bool => ContentRules::schemeProblem($scheme) === null)),
            extensions: $this->extensions,
        );
        $html = new ContentHtml($rules);
        $written = is_array($content) ? ContentDocument::toHtml((new ContentDocument($rules))->sanitize($content), $this->colors) : (string) $content;
        $attached = ContentHtml::attach($html->sanitize($written), function (string $file, ?string $given) use ($url): ?array {
            $given ??= $url($file);

            return $given === null ? null : [$file, $given];
        });

        return $html->replace(
            $attached,
            fn (CustomBlock $block): string => $block->render()->toHtml(),
            fn (string $name): string|Htmlable|null => $this->mergeTags === null ? null : ($this->mergeTags)($name),
        );
    }

    private function url(string $file): string
    {
        $disk = $this->storage->disk();

        return $this->storage->isPublic() ? $disk->url($file) : $disk->temporaryUrl($file, now()->addMinutes(self::LIFETIME_MINUTES));
    }
}
