<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Form\Condition;
use Halogen\Form\FormValues;
use Halogen\Schema\Expr;
use Halogen\Schema\ExprAnd;
use Halogen\Schema\ExprContains;
use Halogen\Schema\ExprCountGt;
use Halogen\Schema\ExprEq;
use Halogen\Schema\ExprFilled;
use Halogen\Schema\ExprGt;
use Halogen\Schema\ExprGte;
use Halogen\Schema\ExprIsIn;
use Halogen\Schema\ExprIsTrue;
use Halogen\Schema\ExprLt;
use Halogen\Schema\ExprLte;
use Halogen\Schema\ExprNot;
use Halogen\Schema\ExprOr;
use Halogen\Schema\ExprStartsWith;
use Halogen\Schema\Operand;
use Halogen\Schema\OperandField;
use Halogen\Schema\OperandValue;
use LogicException;

/**
 * A form as the browser shows it once the page opens, with the conditions of its fields over the values that it starts with.
 *
 * @internal
 */
final readonly class ReadForm
{
    /** @var array<string, array<mixed>> The components that hold a name, by it. */
    private array $fields;

    /** @var array<string, list<array<mixed>>> Each field with the layouts around it, which hide it too. */
    private array $chains;

    private FormValues $submitted;

    /**
     * @param  array<mixed>  $components
     * @param  array<mixed>|null  $record  Null for a form that creates one.
     */
    public function __construct(array $components, private string $operation, ?array $record)
    {
        $this->chains = self::chains($components, []);
        $this->fields = array_map(fn (array $chain): array => $chain[count($chain) - 1], $this->chains);
        $values = [];
        foreach ($this->fields as $name => $field) {
            $values[$name] = $record === null ? $field['default'] ?? null : $record[$name] ?? null;
        }
        $this->submitted = $this->settled(new FormValues($values));
    }

    /** @return list<string> */
    public function names(): array
    {
        return array_keys($this->fields);
    }

    /** @return array<mixed>|null */
    public function field(string $name): ?array
    {
        return $this->fields[$name] ?? null;
    }

    public function isHidden(string $name): bool
    {
        return $this->hides($name, $this->submitted);
    }

    public function isDisabled(string $name): bool
    {
        return $this->disables($name, $this->submitted);
    }

    /**
     * What the browser sends of the form.
     *
     * @param  array<mixed>|null  $record  The values of the page. Null for a form that creates one, which sends the defaults of its fields.
     * @return array<string, mixed>
     */
    public function input(?array $record): array
    {
        $input = [];
        foreach ($this->chains as $name => $chain) {
            $field = $this->fields[$name];
            $isSent = ! $this->isHidden($name) && ! $this->isDisabled($name) && ($field['readOnly'] ?? false) !== true && ! str_ends_with(self::text($field['component'] ?? null), 'Entry');
            // A related record's values are under its relation.
            $around = array_find($chain, fn (array $component): bool => is_array($component['relationship'] ?? null) && ! isset($component['name']));
            $key = $around === null ? $name : self::text(data_get($around, 'relationship.name'));
            if ($isSent && $record === null && array_key_exists('default', $field)) {
                $beside = $input[$key] ?? [];
                $input[$key] = $around === null ? $field['default'] : [...(is_array($beside) ? $beside : []), $name => $field['default']];
            } elseif ($isSent && $record !== null && array_key_exists($key, $record)) {
                $input[$key] = $record[$key];
            }
        }

        return $input;
    }

    private static function text(mixed $value): string
    {
        return is_string($value) ? $value : '';
    }

    private function settled(FormValues $values): FormValues
    {
        $excluded = [];
        for ($round = 0; $round <= count($this->fields); $round++) {
            $submitted = $values->without($excluded);
            $next = array_values(array_filter($this->names(), fn (string $name): bool => $this->hides($name, $submitted) || $this->disables($name, $submitted)));
            if ($next === $excluded) {
                return $submitted;
            }
            $excluded = $next;
        }

        throw new LogicException('The conditions of the form never settle.');
    }

    private function hides(string $name, FormValues $values): bool
    {
        return array_any($this->chains[$name] ?? [], fn (array $component): bool => $this->isOn($component['hiddenOn'] ?? null)
            || isset($component['visibleWhen']) && ! Condition::holds(self::expr($component['visibleWhen']), $values)
            || isset($component['hiddenWhen']) && Condition::holds(self::expr($component['hiddenWhen']), $values));
    }

    private function disables(string $name, FormValues $values): bool
    {
        $field = $this->fields[$name] ?? [];

        return ($field['disabled'] ?? false) === true || $this->isOn($field['disabledOn'] ?? null)
            || isset($field['disabledWhen']) && Condition::holds(self::expr($field['disabledWhen']), $values)
            || array_any($this->chains[$name] ?? [], fn (array $layout): bool => is_array($condition = data_get($layout, 'relationship.disabledWhen')) && Condition::holds(self::expr($condition), $values));
    }

    private function isOn(mixed $operations): bool
    {
        return is_array($operations) && in_array($this->operation, $operations, true);
    }

    /**
     * @param  array<mixed>  $components
     * @param  list<array<mixed>>  $around
     * @return array<string, list<array<mixed>>>
     */
    private static function chains(array $components, array $around): array
    {
        $chains = [];
        foreach ($components as $component) {
            if (! is_array($component)) {
                continue;
            }
            $chain = [...$around, $component];
            // A list of items holds forms of its own.
            if (is_string($component['name'] ?? null)) {
                $chains[$component['name']] = $chain;
            } elseif (is_array($component['children'] ?? null)) {
                $chains = [...$chains, ...self::chains($component['children'], $chain)];
            }
        }

        return $chains;
    }

    private static function expr(mixed $wire): Expr
    {
        $wire = is_array($wire) ? $wire : [];
        $field = is_string($wire['field'] ?? null) ? $wire['field'] : '';
        $value = $wire['value'] ?? null;
        $text = is_string($value) ? $value : '';
        $exprs = fn (): array => array_map(self::expr(...), array_values(is_array($wire['exprs'] ?? null) ? $wire['exprs'] : []));

        return match ($wire['op'] ?? null) {
            'isTrue' => new ExprIsTrue($field),
            'eq' => new ExprEq($field, $value),
            'isIn' => new ExprIsIn($field, array_values(is_array($wire['values'] ?? null) ? $wire['values'] : [])),
            'filled' => new ExprFilled($field),
            'gt' => new ExprGt($field, self::operand($wire['than'] ?? null)),
            'gte' => new ExprGte($field, self::operand($wire['than'] ?? null)),
            'lt' => new ExprLt($field, self::operand($wire['than'] ?? null)),
            'lte' => new ExprLte($field, self::operand($wire['than'] ?? null)),
            'contains' => new ExprContains($field, $text),
            'startsWith' => new ExprStartsWith($field, $text),
            'countGt' => new ExprCountGt(is_int($wire['count'] ?? null) ? $wire['count'] : 0, $field),
            'and' => new ExprAnd($exprs()),
            'or' => new ExprOr($exprs()),
            'not' => new ExprNot(self::expr($wire['expr'] ?? null)),
            default => throw new LogicException('The page holds an expression that the contract lacks: '.json_encode($wire)),
        };
    }

    private static function operand(mixed $wire): Operand
    {
        return is_array($wire) && is_string($wire['field'] ?? null) ? new OperandField($wire['field']) : new OperandValue(is_array($wire) ? $wire['value'] ?? null : null);
    }
}
