<?php

declare(strict_types=1);

namespace Halogen\Testing;

use LogicException;
use OpenSSLAsymmetricKey;
use stdClass;

/**
 * A device with one passkey, such as a laptop's fingerprint reader, which answers the panel's WebAuthn ceremonies as the
 * browser does, at the origin of `app.url`. Its user always verifies themselves.
 *
 *     $laptop = new FakeAuthenticator;
 *     $options = $this->getJson('/admin/multi-factor-authentication/passkeys/create')->getContent();
 *     $this->post('/admin/multi-factor-authentication/passkeys', ['name' => 'Work laptop', 'credential' => $laptop->create($options)]);
 */
final class FakeAuthenticator
{
    private const int PRESENT = 0x01;

    private const int VERIFIED = 0x04;

    private const int ATTESTED = 0x40;

    /** How many times the passkey signed. Setting it back makes the device a copy. */
    public int $counter = 0;

    public bool $isUserVerified = true;

    /** Where the user is, as their browser tells. The scheme, host and port of `app.url`, unless set. */
    public ?string $origin = null;

    /** The domain that the device signs for. The host of `app.url`, unless set. */
    public ?string $relyingParty = null;

    private ?string $userHandle = null;

    private readonly OpenSSLAsymmetricKey $key;

    /** @param string $id The credential ID, one for each device of a user. */
    public function __construct(private readonly string $id = 'halogen-fake-authenticator')
    {
        $this->key = openssl_pkey_new(['private_key_type' => OPENSSL_KEYTYPE_EC, 'curve_name' => 'prime256v1']) ?: throw new LogicException('OpenSSL made no key: '.openssl_error_string());
    }

    /**
     * What `navigator.credentials.create` returns, as JSON.
     *
     * @param  string  $options  The JSON that the panel's `passkeys/create` answered.
     */
    public function create(string $options): string
    {
        $asked = self::asked($options);
        $user = $asked->user ?? null;
        $this->userHandle = self::decoded($user instanceof stdClass ? $user->id ?? null : null);
        /** @var array{ec: array{x: string, y: string}} $details */
        $details = openssl_pkey_get_details($this->key);
        [$x, $y] = array_map(fn (string $part): string => str_pad($part, 32, "\0", STR_PAD_LEFT), [$details['ec']['x'], $details['ec']['y']]);
        // The CBOR of a COSE key: EC2, ES256, P-256, and its point.
        $public = "\xA5\x01\x02\x03\x26\x20\x01\x21\x58\x20{$x}\x22\x58\x20{$y}";
        // The zero AAGUID names no model.
        $data = $this->data(self::ATTESTED).str_repeat("\0", 16).pack('n', strlen($this->id)).$this->id.$public;
        $attestation = "\xA3\x63fmt\x64none\x67attStmt\xA0\x68authData\x59".pack('n', strlen($data)).$data;

        return $this->credential(['attestationObject' => $attestation, 'clientDataJSON' => $this->client('webauthn.create', $asked)]);
    }

    /**
     * What `navigator.credentials.get` returns, as JSON. The passkey's counter grows with each.
     *
     * @param  string  $options  The JSON of the challenge page's `passkeyOptions`, or that the login's `login/passkey` answered.
     */
    public function get(string $options): string
    {
        $this->counter++;
        $client = $this->client('webauthn.get', self::asked($options));
        $data = $this->data(0);
        $signature = '';
        openssl_sign($data.hash('sha256', $client, true), $signature, $this->key, OPENSSL_ALGO_SHA256);
        assert(is_string($signature));

        return $this->credential(['authenticatorData' => $data, 'clientDataJSON' => $client, 'signature' => $signature, ...($this->userHandle === null ? [] : ['userHandle' => $this->userHandle])]);
    }

    /** @param array<string, string> $response */
    private function credential(array $response): string
    {
        $id = self::encoded($this->id);

        return json_encode(['id' => $id, 'rawId' => $id, 'type' => 'public-key', 'response' => array_map(self::encoded(...), $response)], JSON_THROW_ON_ERROR);
    }

    private function data(int $flags): string
    {
        $flags |= self::PRESENT | ($this->isUserVerified ? self::VERIFIED : 0);

        return hash('sha256', $this->relyingParty ?? (string) parse_url(config()->string('app.url'), PHP_URL_HOST), true).chr($flags).pack('N', $this->counter);
    }

    private function client(string $ceremony, stdClass $asked): string
    {
        $url = parse_url(config()->string('app.url'));
        $port = isset($url['port']) ? ":{$url['port']}" : '';

        return json_encode([
            'type' => $ceremony,
            'challenge' => $asked->challenge ?? throw new LogicException('The options of the ceremony hold no challenge.'),
            'origin' => $this->origin ?? ($url['scheme'] ?? '').'://'.($url['host'] ?? '').$port,
            'crossOrigin' => false,
        ], JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES);
    }

    private static function asked(string $options): stdClass
    {
        $read = json_decode($options);
        $asked = $read instanceof stdClass ? $read->publicKey ?? null : null;

        return $asked instanceof stdClass ? $asked : throw new LogicException("These are no options of a ceremony: {$options}");
    }

    private static function encoded(string $bytes): string
    {
        return rtrim(strtr(base64_encode($bytes), '+/', '-_'), '=');
    }

    private static function decoded(mixed $text): string
    {
        return (string) base64_decode(strtr(is_string($text) ? $text : '', '-_', '+/'), true);
    }
}
