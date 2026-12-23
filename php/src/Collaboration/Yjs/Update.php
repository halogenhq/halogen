<?php

declare(strict_types=1);

namespace Halogen\Collaboration\Yjs;

/**
 * An update in Yjs's first encoding, which a draft's whole state is too: what each client inserted, by its clock, and
 * what was deleted. The server merges updates and never builds the document that they describe.
 *
 * @internal
 */
final readonly class Update
{
    private const int MAX_CLOCK = 0xFFFFFFFF;

    /**
     * @param  array<int, list<Block>>  $clients  The blocks of each client, in the order of their clocks.
     * @param  array<int, list<array{int, int}>>  $deleted  The clock and the length of each deleted range, by client.
     */
    public function __construct(public array $clients, public array $deleted = []) {}

    /** @throws InvalidUpdate */
    public static function decode(string $bytes): self
    {
        $reader = new Reader($bytes);
        $clients = $deleted = [];
        for ($left = $reader->integer(); $left > 0; $left--) {
            $count = $reader->integer();
            $client = $reader->integer();
            $clock = $reader->integer();
            if (isset($clients[$client])) {
                throw new InvalidUpdate;
            }
            $clients[$client] = [];
            for (; $count > 0; $count--) {
                $block = self::block($reader, $client, $clock);
                $clock = $block->end();
                if ($clock > self::MAX_CLOCK) {
                    throw new InvalidUpdate;
                }
                if ($block->length > 0) {
                    $clients[$client][] = $block;
                }
            }
        }
        for ($left = $reader->integer(); $left > 0; $left--) {
            $client = $reader->integer();
            for ($count = $reader->integer(); $count > 0; $count--) {
                $range = [$reader->integer(), $reader->integer()];
                if ($range[0] + $range[1] > self::MAX_CLOCK) {
                    throw new InvalidUpdate;
                }
                $deleted[$client][] = $range;
            }
        }
        $reader->end();

        return new self($clients, $deleted);
    }

    /**
     * @return array<int, int> The clock that a browser has of each client, from a state vector.
     *
     * @throws InvalidUpdate
     */
    public static function vector(string $bytes): array
    {
        $reader = new Reader($bytes);
        $clocks = [];
        for ($left = $reader->integer(); $left > 0; $left--) {
            $client = $reader->integer();
            $clocks[$client] = $reader->integer();
        }
        $reader->end();

        return $clocks;
    }

    public function encode(): string
    {
        $clients = $this->clients;
        // As Yjs writes them, whose browsers read the highest client first.
        krsort($clients);
        $written = [];
        foreach ($clients as $client => $blocks) {
            $blocks = self::joined($blocks);
            if ($blocks !== []) {
                $written[] = self::integer(count($blocks)).self::integer($client).self::integer($blocks[0]->clock).implode('', array_map(self::written(...), $blocks));
            }
        }
        $deleted = array_filter(array_map(self::ranges(...), $this->deleted));
        krsort($deleted);
        $ranges = '';
        foreach ($deleted as $client => $of) {
            $ranges .= self::integer($client).self::integer(count($of));
            foreach ($of as [$clock, $length]) {
                $ranges .= self::integer($clock).self::integer($length);
            }
        }

        return self::integer(count($written)).implode('', $written).self::integer(count($deleted)).$ranges;
    }

    public function merge(self $other): self
    {
        $clients = $this->clients;
        foreach ($other->clients as $client => $blocks) {
            $clients[$client] = self::interleaved([...$clients[$client] ?? [], ...$blocks]);
        }
        $deleted = $this->deleted;
        foreach ($other->deleted as $client => $ranges) {
            $deleted[$client] = [...$deleted[$client] ?? [], ...$ranges];
        }

        return new self($clients, $deleted);
    }

    /**
     * What a browser lacks.
     *
     * @param  array<int, int>  $clocks  The clock that it has of each client.
     */
    public function since(array $clocks): self
    {
        $clients = [];
        foreach ($this->clients as $client => $blocks) {
            $from = $clocks[$client] ?? 0;
            $lacks = array_filter($blocks, fn (Block $block): bool => $block->end() > $from);
            $clients[$client] = array_values(array_map(fn (Block $block): Block => $block->from($from), $lacks));
        }

        return new self($clients, $this->deleted);
    }

    public function find(BlockId $id): ?Block
    {
        $blocks = $this->clients[$id->client] ?? [];
        for ($low = 0, $high = count($blocks) - 1; $low <= $high;) {
            $middle = intdiv($low + $high, 2);
            $block = $blocks[$middle];
            if ($id->clock < $block->clock) {
                $high = $middle - 1;
            } elseif ($id->clock >= $block->end()) {
                $low = $middle + 1;
            } else {
                return $block;
            }
        }

        return null;
    }

    public function isDeleted(Block $block): bool
    {
        if ($block->kind === Kind::Deleted) {
            return true;
        }
        foreach ($this->deleted[$block->client] ?? [] as [$clock, $length]) {
            if ($clock <= $block->clock && $block->clock < $clock + $length) {
                return true;
            }
        }

        return false;
    }

    /**
     * The blocks of one client in the order of their clocks, each clock once, with what the server hasn't received yet
     * marked as skipped.
     *
     * @param  list<Block>  $blocks
     * @return list<Block>
     */
    private static function interleaved(array $blocks): array
    {
        $blocks = array_filter($blocks, fn (Block $block): bool => $block->kind !== Kind::Skipped);
        usort($blocks, fn (Block $a, Block $b): int => $a->clock <=> $b->clock);
        $kept = [];
        $clock = $blocks[0]->clock ?? 0;
        foreach ($blocks as $block) {
            if ($block->end() <= $clock) {
                continue;
            }
            if ($block->clock > $clock) {
                $kept[] = new Block($block->client, $clock, $block->clock - $clock, Kind::Skipped);
            }
            $kept[] = $block->from($clock);
            $clock = $block->end();
        }

        return $kept;
    }

    /**
     * @param  list<Block>  $blocks
     * @return list<Block>
     */
    private static function joined(array $blocks): array
    {
        $joined = [];
        $last = null;
        foreach ($blocks as $block) {
            // An update starts with no gap.
            if ($last === null && $block->kind === Kind::Skipped) {
                continue;
            }
            $both = $last?->with($block);
            if ($both !== null) {
                array_pop($joined);
            }
            $joined[] = $last = $both ?? $block;
        }

        return $joined;
    }

    /**
     * @param  list<array{int, int}>  $ranges
     * @return list<array{int, int}>
     */
    private static function ranges(array $ranges): array
    {
        sort($ranges);
        $merged = [];
        foreach ($ranges as [$clock, $length]) {
            $last = array_key_last($merged);
            if ($last !== null && $clock <= $merged[$last][0] + $merged[$last][1]) {
                $merged[$last][1] = max($merged[$last][1], $clock + $length - $merged[$last][0]);
            } elseif ($length > 0) {
                $merged[] = [$clock, $length];
            }
        }

        return $merged;
    }

    private static function block(Reader $reader, int $client, int $clock): Block
    {
        $info = $reader->byte();
        $kind = Kind::tryFrom($info & 0x1F) ?? throw new InvalidUpdate;
        if (! $kind->isPlaced()) {
            return new Block($client, $clock, $reader->integer(), $kind);
        }
        $origin = ($info & 0x80) === 0 ? null : $reader->id();
        $rightOrigin = ($info & 0x40) === 0 ? null : $reader->id();
        $parent = $key = null;
        if ($origin === null && $rightOrigin === null) {
            $parent = $reader->integer() === 1 ? $reader->text() : $reader->id();
            $key = ($info & 0x20) === 0 ? null : $reader->text();
        }
        [$length, $content] = self::content($reader, $kind);

        return new Block($client, $clock, $length, $kind, $origin, $rightOrigin, $parent, $key, $content);
    }

    /** @return array{int, string|list<string>} */
    private static function content(Reader $reader, Kind $kind): array
    {
        switch ($kind) {
            case Kind::Deleted:
                return [$reader->integer(), ''];
            case Kind::Text:
                $text = $reader->text();

                return [intdiv(strlen(mb_convert_encoding($text, 'UTF-16LE', 'UTF-8')), 2), $text];
            case Kind::Json:
            case Kind::Any:
                $units = [];
                for ($left = $reader->integer(); $left > 0; $left--) {
                    $units[] = $reader->raw($kind === Kind::Any ? $reader->value(...) : function () use ($reader): void {
                        $json = $reader->text();
                        if ($json !== 'undefined' && ! json_validate($json)) {
                            throw new InvalidUpdate;
                        }
                    });
                }

                return [count($units), $units];
            case Kind::Binary:
                return [1, $reader->raw($reader->bytes(...))];
            case Kind::Embed:
                return [1, $reader->raw($reader->json(...))];
            case Kind::Format:
                return [1, $reader->raw(fn (): array => [$reader->text(), $reader->json()])];
            case Kind::Type:
                return [1, $reader->raw(function () use ($reader): void {
                    $of = $reader->integer();
                    if ($of > 6) {
                        throw new InvalidUpdate;
                    }
                    // An element and a hook have a name.
                    if ($of === 3 || $of === 5) {
                        $reader->text();
                    }
                })];
            default:
                return [1, $reader->raw(function () use ($reader): void {
                    $reader->text();
                    $reader->value();
                })];
        }
    }

    private static function written(Block $block): string
    {
        if (! $block->kind->isPlaced()) {
            return chr($block->kind->value).self::integer($block->length);
        }
        $hasNeighbour = $block->origin !== null || $block->rightOrigin !== null;
        $info = $block->kind->value | ($block->origin === null ? 0 : 0x80) | ($block->rightOrigin === null ? 0 : 0x40) | ($block->key === null ? 0 : 0x20);
        $written = chr($info);
        foreach (array_filter([$block->origin, $block->rightOrigin]) as $id) {
            $written .= self::id($id);
        }
        if (! $hasNeighbour) {
            $written .= $block->parent instanceof BlockId ? self::integer(0).self::id($block->parent) : self::integer(1).self::text((string) $block->parent);
            $written .= $block->key === null ? '' : self::text($block->key);
        }

        return $written.match (true) {
            is_array($block->content) => self::integer(count($block->content)).implode('', $block->content),
            $block->kind === Kind::Text => self::text($block->content),
            $block->kind === Kind::Deleted => self::integer($block->length),
            default => $block->content,
        };
    }

    private static function id(BlockId $id): string
    {
        return self::integer($id->client).self::integer($id->clock);
    }

    public static function text(string $text): string
    {
        return self::integer(strlen($text)).$text;
    }

    private static function integer(int $value): string
    {
        for ($written = ''; $value > 0x7F; $value >>= 7) {
            $written .= chr(0x80 | ($value & 0x7F));
        }

        return $written.chr($value);
    }
}
