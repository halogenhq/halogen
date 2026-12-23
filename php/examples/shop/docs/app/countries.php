<?php

declare(strict_types=1);

// #region tables/filters/select-filter-countries
use App\Models\Customer;

/** @return array<string, string> The first 50 countries that customers live in whose name holds `$search`. */
function countriesMatching(string $search): array
{
    $countries = Customer::query()->whereLike('country', "%{$search}%")->distinct()->orderBy('country')->limit(50)->get('country');

    return $countries->mapWithKeys(fn (Customer $customer): array => [$customer->country => $customer->country])->all();
}

/**
 * @param  list<string>  $countries
 * @return array<string, string> Those that a customer lives in.
 */
function countryLabels(array $countries): array
{
    $known = Customer::query()->whereIn('country', $countries)->distinct()->get('country');

    return $known->mapWithKeys(fn (Customer $customer): array => [$customer->country => $customer->country])->all();
}
// #endregion tables/filters/select-filter-countries
