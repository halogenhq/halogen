<?php

declare(strict_types=1);

namespace Halogen\RichContent;

/**
 * What a TipTap extension of your own adds to an editor, which your JavaScript registers under the same name. The
 * content keeps the elements, nodes and marks that it lists, each with these attributes alone.
 */
final class RichContentExtension
{
    /** @var array<string, list<string>> */
    public private(set) array $elements = [];

    /** @var array<string, list<string>> */
    public private(set) array $nodes = [];

    /** @var array<string, list<string>> */
    public private(set) array $marks = [];

    private function __construct(public readonly string $name) {}

    public static function make(string $name): self
    {
        return new self($name);
    }

    /** An HTML element that the extension writes, as `element('aside', 'data-tone')` does. */
    public function element(string $element, string ...$attributes): self
    {
        $this->elements[strtolower($element)] = array_map(strtolower(...), array_values($attributes));

        return $this;
    }

    /** A node of a JSON document, by its TipTap name. */
    public function node(string $name, string ...$attributes): self
    {
        $this->nodes[$name] = array_values($attributes);

        return $this;
    }

    /** A mark of a JSON document, by its TipTap name. */
    public function mark(string $name, string ...$attributes): self
    {
        $this->marks[$name] = array_values($attributes);

        return $this;
    }

    /** @internal */
    public function problem(): ?string
    {
        foreach ($this->elements as $element => $attributes) {
            if (in_array($element, ['script', 'style', 'iframe', 'object', 'embed', 'template', 'noscript', 'svg', 'math'], true)) {
                return "has the extension [{$this->name}], which would keep <{$element}> in the content.";
            }
            $unsafe = array_find($attributes, fn (string $attribute): bool => str_starts_with($attribute, 'on') || in_array($attribute, ['style', 'srcdoc'], true));
            if ($unsafe !== null) {
                return "has the extension [{$this->name}], which would keep [{$unsafe}] of <{$element}> in the content.";
            }
        }

        return null;
    }
}
