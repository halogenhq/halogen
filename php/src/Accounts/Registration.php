<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Action\Input;
use Illuminate\Contracts\Auth\Authenticatable;

/**
 * The page where a guest creates an account. The panel asks for the password itself, below the form.
 *
 * @template TData of Input
 *
 * @extends AccountPage<TData>
 */
abstract class Registration extends AccountPage
{
    /**
     * Creates the user, whom the panel logs in. It runs in a transaction.
     *
     * @param  TData  $data
     * @param  string  $password  The hash to store.
     */
    abstract public function register(Input $data, string $password): Authenticatable;
}
