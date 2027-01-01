<?php

declare(strict_types=1);

namespace Docs\Results;

use App\Models\Customer;
use Illuminate\Support\Str;

/** Stands for the service that stores the hash of each key. */
final class ApiKeys
{
    /** @return object{id: string, secret: string} */
    public function rotate(Customer $customer): object
    {
        return (object) ['id' => "customer-{$customer->id}", 'secret' => Str::random(40)];
    }
}
