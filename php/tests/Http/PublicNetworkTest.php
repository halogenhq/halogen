<?php

declare(strict_types=1);

use Halogen\Network\AddressProblem;
use Halogen\Network\AddressRefused;
use Halogen\Network\Dns;
use Halogen\Network\PublicNetwork;
use Illuminate\Http\Client\ConnectionException;

/** @param list<string> $addresses What the lookup of any host answers. */
function network(array $addresses = ['93.184.215.14']): PublicNetwork
{
    return new PublicNetwork(new class($addresses) extends Dns
    {
        /** @param list<string> $addresses */
        public function __construct(private array $addresses) {}

        public function addresses(string $host): array
        {
            return $this->addresses;
        }
    });
}

function problemOf(Closure $refused): ?AddressProblem
{
    try {
        $refused();
    } catch (AddressRefused $exception) {
        return $exception->problem;
    }

    return null;
}

it('says what is wrong with an address that a user typed', function (string $url, ?AddressProblem $problem) {
    $network = network();
    expect(problemOf(fn () => $network->check($url, ['erp.internal', '10.0.0.5', 'erp_api'])))->toBe($problem);
})->with([
    ['https://shop.example/hooks', null],
    ['https://1.1.1.1:8443/hooks', null],
    ['http://ERP.internal:8080/hooks', null],
    ['http://10.0.0.5/hooks', null],
    ['http://erp_api/hooks', null],
    ['https://münchen.example/hooks', null],
    ['https://shop.example./hooks', null],
    ['shop.example', AddressProblem::NotUrl],
    ['https:///hooks', AddressProblem::NotUrl],
    ['http://shop.example/hooks', AddressProblem::NotHttps],
    ['ftp://erp.internal/hooks', AddressProblem::NotHttps],
    ['https://user@shop.example/hooks', AddressProblem::UserInfo],
    ['https://10.0.0.6/hooks', AddressProblem::NotPublic],
    ['https://[::1]/hooks', AddressProblem::NotPublic],
    ['https://2130706433/hooks', AddressProblem::NotPublic],
    ['https://0x7f.1/hooks', AddressProblem::NotPublic],
    ['https://１２７.0.0.1/hooks', AddressProblem::NotPublic],
    ['https://a%2eb.example/hooks', AddressProblem::NotUrl],
    ['https://-shop.example/hooks', AddressProblem::NotUrl],
]);

it('sends a request to the address that it checked, without a redirect or a proxy', function () {
    expect(network()->options('https://shop.example/hooks'))->toBe([
        'allow_redirects' => false, 'proxy' => '', 'curl' => [CURLOPT_RESOLVE => ['shop.example:443:93.184.215.14']],
    ]);
});

it('has curl look up the name that it checked', function (string $url, array $options) {
    expect(network()->options($url))->toBe(['allow_redirects' => false, 'proxy' => '', ...$options]);
})->with([
    'an international name' => ['https://münchen.example/hooks', ['idn_conversion' => true, 'curl' => [CURLOPT_RESOLVE => ['xn--mnchen-3ya.example:443:93.184.215.14']]]],
    'a name with a last dot' => ['https://shop.example.:8443/hooks', ['curl' => [CURLOPT_RESOLVE => ['shop.example.:8443:93.184.215.14', 'shop.example:8443:93.184.215.14']]]],
]);

it('refuses a host with a private address, and not one that the application allows', function () {
    $network = network(['93.184.215.14', '10.0.0.6']);
    expect(problemOf(fn () => $network->options('https://shop.example/hooks')))->toBe(AddressProblem::NotPublic)
        ->and($network->options('http://shop.example/hooks', ['shop.example']))->toBe(['allow_redirects' => false, 'proxy' => ''])
        ->and(fn () => network([])->options('https://shop.example/hooks'))->toThrow(ConnectionException::class);
});
