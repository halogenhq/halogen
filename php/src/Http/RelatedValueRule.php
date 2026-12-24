<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Form\Field;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Validation\ValidationException;

/**
 * Lets a related value refuse what the field's own rules took, a blank one too.
 *
 * @internal
 */
final class RelatedValueRule implements ValidationRule
{
    public bool $implicit = true;

    public function __construct(private readonly RelatedFields $related, private readonly CheckedForm $form, private readonly Field $field) {}

    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        try {
            $this->related->check($this->form, $this->field, $value);
        } catch (ValidationException $refused) {
            foreach ($refused->validator->errors()->keys() as $path) {
                $fail($path, $refused->validator->errors()->first($path));
            }
        }
    }
}
