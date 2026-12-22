<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\Checkbox;
use Halogen\Schema\FieldBase;
use Halogen\Schema\Form;
use Halogen\Schema\Map;
use Halogen\Schema\PageComponent;
use Halogen\Schema\TextInput;
use Halogen\Schema\TextInputType;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final class LoginController
{
    public function show(PanelDefinition $panel): Response
    {
        $catalog = Catalog::current();

        return Inertia::render(PageComponent::AuthLogin->value, [
            'url' => $panel->url('login'),
            'form' => new Form(new Map(['default' => 1]), [
                new TextInput(
                    new FieldBase($catalog->message('auth.login.fields.email'), 'email', required: true, autofocus: true),
                    autocomplete: Autocomplete::Username,
                    type: TextInputType::Email,
                ),
                new TextInput(
                    new FieldBase($catalog->message('auth.login.fields.password'), 'password', required: true),
                    autocomplete: Autocomplete::CurrentPassword,
                    type: TextInputType::Password,
                ),
                new Checkbox(new FieldBase($catalog->message('auth.login.fields.remember'), 'remember', required: false)),
            ]),
        ]);
    }
}
