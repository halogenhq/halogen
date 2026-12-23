<?php

declare(strict_types=1);

namespace Halogen\Collaboration\Yjs;

/**
 * The images of an editor's document, which name a file that they attach in their `id`.
 *
 * @internal
 */
final class Images
{
    /** @var array<int, array<int, list<Block>>> The attributes that each client's clock is right before. */
    private array $following = [];

    /** @var array<string, list<Block>> The first attributes set on each element under each name. */
    private array $first = [];

    private function __construct(private readonly Update $state)
    {
        foreach ($state->clients as $blocks) {
            foreach ($blocks as $block) {
                if (! $block->kind->isPlaced()) {
                    continue;
                }
                if ($block->origin !== null) {
                    $this->following[$block->origin->client][$block->origin->clock][] = $block;
                } elseif ($block->parent instanceof BlockId && $block->key !== null) {
                    $this->first[self::name($block->parent, $block->key)][] = $block;
                }
            }
        }
    }

    /**
     * The update that puts each stored file in the place of the token that its images hold, or null when none does.
     *
     * @param  array<string, array{string, ?string}>  $files  The path of each file and its URL, by its token.
     */
    public static function settle(Update $state, array $files): ?Update
    {
        $images = new self($state);
        do {
            $client = random_int(1, 0xFFFFFFFF);
        } while (isset($state->clients[$client]));
        $written = [];
        $deleted = [];
        foreach ($state->clients as $blocks) {
            foreach ($blocks as $block) {
                if ($block->kind !== Kind::Type || $block->content !== chr(3).Update::text('image') || $state->isDeleted($block)) {
                    continue;
                }
                $image = new BlockId($block->client, $block->clock);
                $token = $images->current($image, 'id');
                $file = $token === null || $state->isDeleted($token) ? null : $files[self::value($token)] ?? null;
                if ($file === null) {
                    continue;
                }
                foreach (['id' => $file[0], 'src' => $file[1]] as $key => $value) {
                    $current = $images->current($image, $key);
                    if ($current !== null && ! $state->isDeleted($current)) {
                        $deleted[$current->client][] = [$current->end() - 1, 1];
                    }
                    if ($value !== null) {
                        $origin = $current === null ? null : new BlockId($current->client, $current->end() - 1);
                        $content = [chr(119).Update::text($value)];
                        $written[] = new Block($client, count($written), 1, Kind::Any, $origin, null, $origin === null ? $image : null, $origin === null ? $key : null, $content);
                    }
                }
            }
        }

        return $written === [] ? null : new Update([$client => $written], $deleted);
    }

    /** The last that was set. Of those set at the same time, that of the highest client, as every browser decides. */
    private function current(BlockId $element, string $key): ?Block
    {
        $current = null;
        $set = $this->first[self::name($element, $key)] ?? [];
        while ($set !== []) {
            $current = array_reduce($set, fn (?Block $last, Block $block): Block => $last === null || $block->client >= $last->client ? $block : $last);
            $set = $this->following[$current->client][$current->end() - 1] ?? [];
        }

        return $current;
    }

    private static function value(Block $attribute): string
    {
        $written = is_array($attribute->content) ? $attribute->content[count($attribute->content) - 1] ?? '' : '';
        $reader = new Reader($written);

        return $written !== '' && $reader->byte() === 119 ? $reader->text() : '';
    }

    private static function name(BlockId $element, string $key): string
    {
        return "{$element->client}:{$element->clock}:{$key}";
    }
}
