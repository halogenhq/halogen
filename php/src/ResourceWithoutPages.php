<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Table\Table;
use Illuminate\Contracts\Validation\Rule;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Database\Eloquent\Model;
use Stringable;

/**
 * A resource that programs alone read and write, such as what a provider reports. The panel has no page of it, and its
 * records carry no version, so the last write stands. Its `api()` opens it.
 *
 * @template TModel of Model
 *
 * @extends \Halogen\Resource<TModel>
 */
abstract class ResourceWithoutPages extends Resource
{
    /**
     * What a program writes: a class whose constructor takes a value for each column, by its name. Each write sends all of
     * them.
     *
     * @var class-string<Input>|null
     */
    protected ?string $input = null;

    /** @var TModel|null */
    private ?Model $saved = null;

    /**
     * What a program reads of a record: an object whose public properties are the answer. Declare its class as the method's
     * return type.
     *
     * @param  TModel  $record
     */
    abstract public function represent(Model $record): object;

    /**
     * Laravel's rules for what the types of the input don't say, by column.
     *
     * @param  TModel|null  $record  The one that a write updates.
     * @return array<string, list<string|Rule|ValidationRule|Stringable>>
     */
    public function rules(?Model $record): array
    {
        return [];
    }

    /** Only a column that counts the saves is a version here, since no form says what one would cover. */
    public function hasVersionCheck(): bool
    {
        return $this->resolveVersion() !== null;
    }

    /**
     * @internal
     *
     * @param  TModel|null  $record
     */
    final public function saving(?Model $record): static
    {
        $saving = clone $this;
        $saving->saved = $record;

        return $saving;
    }

    /**
     * @internal
     *
     * @return class-string<Input>|null
     */
    final public function input(): ?string
    {
        return $this->input;
    }

    /** @internal */
    final public function hasPages(): bool
    {
        return false;
    }

    final public function form(Columns $columns): Form
    {
        if ($this->input === null) {
            return Form::make([]);
        }
        $rules = $this->rules($this->saved);
        $optional = InputClass::optional($this->input);
        // A rule such as `between` measures a number as one only beside these.
        $numbers = array_filter(array_map(fn (?string $type): ?string => ['int' => 'integer', 'float' => 'numeric'][$type ?? ''] ?? null, InputClass::types($this->input)));

        return Form::make(array_map(function (string $name) use ($rules, $optional, $numbers): Field {
            $field = Hidden::make(new Column($this->model(), $name))->rules([...isset($numbers[$name]) ? [$numbers[$name]] : [], ...$rules[$name] ?? []]);

            return $optional[$name] ? $field : $field->required();
        }, array_keys($optional)));
    }

    final public function table(Columns $columns): Table
    {
        return Table::make([]);
    }
}
