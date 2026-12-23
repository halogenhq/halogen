<?php

declare(strict_types=1);

namespace Halogen\RichContent;

use Halogen\Action\InputClass;
use Halogen\Http\SafeUrl;

/**
 * What an editor's content may hold beside the editor's own elements.
 *
 * @internal
 */
final readonly class ContentRules
{
    // What a link may never run or read, whatever the host asks for.
    private const array REFUSED = ['javascript', 'vbscript', 'data', 'blob', 'file'];

    /**
     * @param  array<string, class-string<CustomBlock>>  $blocks  By id.
     * @param  list<string>|null  $mergeTags  Null for any.
     * @param  list<string>  $colors
     * @param  list<string>  $schemes  Those of a link beside `http`, `https`, `mailto` and `tel`.
     * @param  list<RichContentExtension>  $extensions
     */
    public function __construct(
        public array $blocks = [],
        public bool $hasMentions = false,
        public ?array $mergeTags = [],
        public array $colors = [],
        public array $schemes = [],
        public array $extensions = [],
    ) {}

    public static function schemeProblem(string $scheme): ?string
    {
        return preg_match('/^[a-z][a-z0-9+.-]*$/D', $scheme) !== 1 || in_array($scheme, self::REFUSED, true)
            ? "lets a link take [{$scheme}:], which is no scheme that a page can link to safely. Name one in lowercase, such as `webcal`."
            : null;
    }

    public function isMergeTag(string $name): bool
    {
        return $name !== '' && ($this->mergeTags === null || in_array($name, $this->mergeTags, true));
    }

    public function hasMergeTags(): bool
    {
        return $this->mergeTags !== [];
    }

    public function isLink(string $url): bool
    {
        return SafeUrl::isSafe($url, $this->schemes);
    }

    /** The block that the content stores under the id with that config, or null for one that no longer fits its class. */
    public function block(string $id, mixed $config): ?CustomBlock
    {
        $class = $this->blocks[$id] ?? null;

        return $class === null || ! is_array($config) || $config !== [] && array_is_list($config) ? null : InputClass::decode($class, $config);
    }
}
