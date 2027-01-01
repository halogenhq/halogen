<?php

declare(strict_types=1);

namespace Halogen\Console;

use PhpToken;

/**
 * The code of a panel's provider, as a generator edits it.
 *
 * @internal
 */
final readonly class PanelSource
{
    /** @param list<PhpToken> $tokens Without the spaces and the comments. */
    private function __construct(private string $source, private array $tokens) {}

    /** The source whose asset module of the URL lists the name too, or null where the code is laid out another way. */
    public static function load(string $source, string $url, string $list, string $name): ?string
    {
        $tokens = array_values(array_filter(PhpToken::tokenize($source), fn (PhpToken $token): bool => ! $token->isIgnorable()));
        $panel = new self($source, $tokens);
        if (str_contains($source, $url)) {
            $module = $panel->find('AssetModule', '::', 'make', '(', "'{$url}'", ')');

            return count($module) === 1 ? $panel->add($module[0], $list, "'{$name}'") : null;
        }
        $made = $panel->find('return', 'Panel', '::', 'make', '(');
        if (count($made) !== 1) {
            return null;
        }

        return $panel->add($panel->closing($made[0]), 'assetModules', "AssetModule::make('{$url}')->{$list}(['{$name}'])");
    }

    /** @return list<int> The last token of each place that holds these in a row. */
    private function find(string ...$texts): array
    {
        $found = [];
        foreach (array_keys($this->tokens) as $at) {
            if (array_all(array_values($texts), fn (string $text, int $index): bool => ($this->tokens[$at + $index] ?? null)?->text === $text)) {
                $found[] = $at + count($texts) - 1;
            }
        }

        return $found;
    }

    /** Adds the item to the list that the chain after the token gives the method, or else calls the method at the chain's end. */
    private function add(int $at, string $method, string $item): string
    {
        $operator = null;
        while ($this->tokens[$at + 1]->is(T_OBJECT_OPERATOR) && $this->tokens[$at + 3]->is('(')) {
            $operator = $this->tokens[$at + 1];
            $isMethod = $this->tokens[$at + 2]->text === $method;
            $open = $at + 4;
            $at = $this->closing($at + 3);
            if ($isMethod && $this->tokens[$open]->is('[') && $this->closing($open) === $at - 1) {
                $held = array_slice($this->tokens, $open, $at - $open);

                return array_any($held, fn (PhpToken $token): bool => strtr($token->text, '"', "'") === $item) ? $this->source : $this->append($at - 1, $item);
            }
        }
        $line = $operator === null ? null : $this->lineBefore($operator->pos);

        return $this->insert($this->tokens[$at]->pos + 1, ($line !== null && trim($line) === '' ? "\n{$line}" : '')."->{$method}([{$item}])");
    }

    private function append(int $closing, string $item): string
    {
        $last = $this->tokens[$closing - 1];
        $end = $last->pos + strlen($last->text);
        $line = $this->lineBefore($this->tokens[$closing]->pos);
        if (trim($line) !== '') {
            return $this->insert($end, match (true) {
                $last->is('[') => $item,
                $last->is(',') => " {$item},",
                default => ", {$item}",
            });
        }
        // Above the bracket's line, and so below a comment beside the last item.
        $start = $this->tokens[$closing]->pos - strlen($line);
        $above = $this->lineBefore($last->pos);
        $indent = $last->is('[') ? "{$line}    " : substr($above, 0, strspn($above, " \t"));
        $comma = $last->is(['[', ',']) ? '' : ',';

        return substr($this->source, 0, $end).$comma.substr($this->source, $end, $start - $end)."{$indent}{$item},\n".substr($this->source, $start);
    }

    /** The token that closes what the token at this place opens. */
    private function closing(int $open): int
    {
        $depth = 0;
        for ($at = $open; ; $at++) {
            $depth += match (true) {
                $this->tokens[$at]->is(['(', '[', '{', T_ATTRIBUTE, T_CURLY_OPEN, T_DOLLAR_OPEN_CURLY_BRACES]) => 1,
                $this->tokens[$at]->is([')', ']', '}']) => -1,
                default => 0,
            };
            if ($depth === 0) {
                return $at;
            }
        }
    }

    private function lineBefore(int $position): string
    {
        $before = substr($this->source, 0, $position);

        return substr($before, (int) strrpos($before, "\n") + 1);
    }

    private function insert(int $position, string $text): string
    {
        return substr($this->source, 0, $position).$text.substr($this->source, $position);
    }
}
