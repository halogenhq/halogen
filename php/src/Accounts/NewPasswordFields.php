<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Http\Catalog;
use Halogen\Http\PanelValidator;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\FieldBase;
use Halogen\Schema\Form;
use Halogen\Schema\TextInput;
use Halogen\Schema\TextInputType;
use Illuminate\Support\Str;
use Illuminate\Validation\Rules\Password;
use SensitiveParameter;

/**
 * The password and its confirmation, which a registration's form doesn't hold.
 *
 * @internal
 */
final readonly class NewPasswordFields
{
    public function __construct(private PanelDefinition $panel, private PanelValidator $validator) {}

    public function below(Form $form): Form
    {
        $fields = array_map(fn (string $name): TextInput => new TextInput(
            new FieldBase($this->label($name), $name, required: true),
            autocomplete: Autocomplete::NewPassword,
            revealable: isset($this->panel->shell['withoutRevealablePasswords']) ? Absent::Property : true,
            type: TextInputType::Password,
        ), ['password', 'password_confirmation']);

        return new Form($form->columns, [...$form->components, ...$fields], maxWidth: $form->maxWidth, tableOfContents: $form->tableOfContents);
    }

    /** @param array<mixed> $sent */
    public function validated(#[SensitiveParameter] array $sent): string
    {
        /** @var array{password: string} $validated */
        $validated = $this->validator->make($sent, ['password' => ['bail', 'required', 'string', 'confirmed', Password::defaults()]], attributes: ['password' => Str::lcfirst($this->label('password'))])->validate();

        return $validated['password'];
    }

    private function label(string $name): string
    {
        return Catalog::current()->message("auth.registration.fields.{$name}");
    }
}
