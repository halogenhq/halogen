<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Closure;
use Halogen\Network\AddressProblem;
use Halogen\Network\AddressRefused;
use Halogen\Network\PublicNetwork;
use Illuminate\Contracts\Validation\ValidationRule;

final readonly class PublicAddress implements ValidationRule
{
    /** @param list<string> $privateHosts */
    public function __construct(private array $privateHosts) {}

    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        try {
            app(PublicNetwork::class)->check(is_string($value) ? $value : '', $this->privateHosts);
        } catch (AddressRefused $refused) {
            $fail(match ($refused->problem) {
                AddressProblem::NotUrl => __("The address isn't a valid URL."),
                AddressProblem::NotHttps => __('The address must start with https://.'),
                AddressProblem::UserInfo => __("The address can't hold a user name or a password."),
                AddressProblem::NotPublic => __('The address is a private one. Your application can allow its host.'),
            });
        }
    }
}
