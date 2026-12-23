<?php

declare(strict_types=1);

namespace Halogen\Collaboration\Yjs;

/**
 * A run of a client's clocks: what it inserted at one place, or what is left of it.
 *
 * @internal
 */
final readonly class Block
{
    /**
     * @param  BlockId|string|null  $parent  The type that holds it, or the name of the document's own. Null follows its neighbours'.
     * @param  string|null  $key  Its attribute, in the parent's.
     * @param  string|list<string>  $content  A text, or what each unit was written as. Any other content is as it was written.
     */
    public function __construct(
        public int $client,
        public int $clock,
        public int $length,
        public Kind $kind,
        public ?BlockId $origin = null,
        public ?BlockId $rightOrigin = null,
        public BlockId|string|null $parent = null,
        public ?string $key = null,
        public string|array $content = '',
    ) {}

    public function end(): int
    {
        return $this->clock + $this->length;
    }

    /** What is left of it from the clock on. */
    public function from(int $clock): self
    {
        $offset = $clock - $this->clock;
        if ($offset <= 0) {
            return $this;
        }
        $length = $this->length - $offset;
        if (! $this->kind->isPlaced()) {
            return new self($this->client, $clock, $length, $this->kind);
        }
        $content = match (true) {
            is_array($this->content) => array_slice($this->content, $offset),
            $this->kind === Kind::Text => self::text($this->content, $offset),
            default => $this->content,
        };

        return new self($this->client, $clock, $length, $this->kind, new BlockId($this->client, $clock - 1), $this->rightOrigin, content: $content);
    }

    /** It and the one that the same client wrote right after it, or null when they are two. */
    public function with(self $next): ?self
    {
        if ($this->kind !== $next->kind || $this->end() !== $next->clock) {
            return null;
        }
        $length = $this->length + $next->length;
        if (! $this->kind->isPlaced()) {
            return new self($this->client, $this->clock, $length, $this->kind);
        }
        $follows = $next->origin?->client === $this->client && $next->origin->clock === $this->end() - 1 && $this->rightOrigin == $next->rightOrigin;
        if (! $follows || ! in_array($this->kind, [Kind::Text, Kind::Deleted], true)) {
            return null;
        }
        $content = is_string($this->content) && is_string($next->content) ? $this->content.$next->content : '';

        return new self($this->client, $this->clock, $length, $this->kind, $this->origin, $this->rightOrigin, $this->parent, $this->key, $content);
    }

    /** Yjs counts UTF-16 units, and writes half of a pair as a replacement character. */
    private static function text(string $text, int $offset): string
    {
        $units = substr(mb_convert_encoding($text, 'UTF-16LE', 'UTF-8'), $offset * 2);
        $isHalf = strlen($units) > 1 && (ord($units[1]) & 0xFC) === 0xDC;

        return ($isHalf ? "\u{FFFD}" : '').mb_convert_encoding($isHalf ? substr($units, 2) : $units, 'UTF-8', 'UTF-16LE');
    }
}
