<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\PanelDefinition;
use Halogen\Schema\Autocomplete;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;

/**
 * A page of the panel that a guest fills in. Extend `Login`, `RequestPasswordReset`, `ResetPassword` or `Registration`.
 *
 * @template TData of Input
 */
abstract class AccountPage
{
    /** @var class-string<TData> */
    protected string $data;

    /** @param Columns<TData> $columns A value that `$data` has no part of, such as a captcha's, is `$columns->input('captcha')`. */
    abstract public function form(Columns $columns): Form;

    /**
     * Checks what no field does, such as a captcha, before the panel looks for an account. The page's limits count the
     * request first.
     *
     * @param  TData  $data
     *
     * @throws ValidationException
     */
    public function authenticate(Request $request, Input $data): void {}

    /** @return class-string<TData> */
    final public function data(): string
    {
        return $this->data;
    }

    final public function resolveForm(): Form
    {
        return $this->form(new Columns($this->data));
    }

    /** @internal The users' column that the panel's `loginField()` names. */
    final public static function loginField(): string
    {
        return app()->bound(PanelDefinition::class) ? app(PanelDefinition::class)->accounts->loginField : 'email';
    }

    /** The one that a password manager fills, where the users log in with it. */
    final protected static function emailAutocomplete(): Autocomplete
    {
        return self::loginField() === 'email' ? Autocomplete::Username : Autocomplete::Email;
    }

    /** @param Column<TData, string> $column */
    final protected function passwordInput(Column $column, string $label, Autocomplete $autocomplete): TextInput
    {
        $input = TextInput::make($column)->label($label)->password()->required()->autocomplete($autocomplete);

        return app()->bound(PanelDefinition::class) && isset(app(PanelDefinition::class)->shell['withoutRevealablePasswords']) ? $input : $input->revealable();
    }
}
