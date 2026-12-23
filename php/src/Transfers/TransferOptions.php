<?php

declare(strict_types=1);

namespace Halogen\Transfers;

use Closure;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\FormComponent;
use Halogen\Http\ActionForm;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;

/**
 * What the dialog of an export or an import asks for beside its own fields, as an action's modal does.
 *
 * @internal
 */
final readonly class TransferOptions
{
    private const string MEMBER = 'options';

    public function __construct(private ActionForm $form) {}

    /**
     * @template TInput of Input
     *
     * @param  'export'|'import'  $transfer
     * @param  class-string<TInput>  $input
     * @param  Closure(Columns<TInput>): list<Field|FormComponent>  $components
     */
    public static function ask(string $transfer, string $input, Closure $components): BoundAction
    {
        /** @var Definition<Model, Input> $definition */
        $definition = new Definition;
        /** @var Closure(Columns<Input>): list<Field|FormComponent> $components */
        $definition->schema($input, $components);

        return new BoundAction($transfer, ActionKind::Resource, $definition, form: Form::make($components(new Columns($input))));
    }

    /**
     * Those that the user chose, for the transfer's later requests and jobs.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    public function chosen(Resource $resource, ?BoundAction $options, mixed $sent): array
    {
        if ($options === null) {
            return [];
        }
        try {
            return $this->form->values($resource, $options, is_array($sent) ? $sent : []);
        } catch (ValidationException $invalid) {
            $errors = $invalid->errors();

            throw ValidationException::withMessages(array_combine(array_map(fn (string $path): string => self::MEMBER.".{$path}", array_keys($errors)), $errors));
        }
    }

    /** @param array<string, mixed> $values As `chosen()` returned them. */
    public static function input(?BoundAction $options, array $values): Input
    {
        return $options?->input($values) ?? new NoInput;
    }
}
