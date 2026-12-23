<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

/** @internal */
final class Template
{
    /**
     * Names a field in each `{}`. A brace of the text is written twice.
     *
     * @param  list<Column<Model|Input, mixed>>  $columns
     */
    public static function fill(string $template, array $columns): string
    {
        $filled = preg_replace_callback('/\{\{|\}\}|\{\}|[{}]/', function (array $found) use ($template, &$columns): string {
            if ($found[0] === '{{' || $found[0] === '}}') {
                return $found[0];
            }
            if ($found[0] !== '{}') {
                throw new InvalidArgumentException("The template [{$template}] has a lone `{$found[0]}`: write it twice for a brace of the text.");
            }
            $column = array_shift($columns)
                ?? throw new InvalidArgumentException("The template [{$template}] has more `{}` than fields.");

            return "{{$column->name()}}";
        }, $template);
        if ($columns !== []) {
            throw new InvalidArgumentException("The template [{$template}] takes a `{}` for each of its fields.");
        }

        return (string) $filled;
    }
}
