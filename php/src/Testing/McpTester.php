<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Illuminate\Testing\TestResponse;
use LogicException;
use SensitiveParameter;
use Symfony\Component\HttpFoundation\Response;

/** Calls a panel's MCP server as an AI client does. It shows its user the questions of the server, unless `capabilities()` says otherwise. */
final class McpTester
{
    private const string VERSION = '2026-07-28';

    /** @var array<string, mixed> */
    private array $capabilities = ['elicitation' => ['form' => []]];

    /** @var array<string, array<string, mixed>> The calls that the server asked about, by the state of its question. */
    private array $asked = [];

    /**
     * @internal
     *
     * @param  Closure(string, string, array<mixed>, array<string, string>): TestResponse<Response>  $send
     */
    public function __construct(private readonly Closure $send, private readonly string $url, #[SensitiveParameter] private readonly string $token) {}

    /**
     * What the client can do, by MCP's names, such as `['elicitation' => ['url' => []]]` for one that opens a page.
     *
     * @param  array<string, mixed>  $capabilities
     */
    public function capabilities(array $capabilities): self
    {
        $this->capabilities = $capabilities;

        return $this;
    }

    /** @return list<string> The names of the tools that the token gives. */
    public function tools(): array
    {
        /** @var list<string> */
        return $this->call('tools/list')->assertOk()->json('result.tools.*.name');
    }

    /**
     * Runs a tool. Its answer is in `result.structuredContent`.
     *
     * @param  array<string, mixed>  $arguments
     * @return TestResponse<Response>
     */
    public function tool(string $name, array $arguments = []): TestResponse
    {
        return $this->run(['name' => $name, 'arguments' => (object) $arguments]);
    }

    /**
     * Says yes to what the server asked, and repeats the call.
     *
     * @param  TestResponse<Response>  $asked
     * @return TestResponse<Response>
     */
    public function accept(TestResponse $asked): TestResponse
    {
        return $this->reply($asked, ['action' => 'accept', 'content' => ['confirm' => true]]);
    }

    /**
     * Says no to what the server asked.
     *
     * @param  TestResponse<Response>  $asked
     * @return TestResponse<Response>
     */
    public function decline(TestResponse $asked): TestResponse
    {
        return $this->reply($asked, ['action' => 'decline']);
    }

    /**
     * Sends any other method of the protocol, such as `tasks/get`.
     *
     * @param  array<string, mixed>  $params
     * @return TestResponse<Response>
     */
    public function call(string $method, array $params = []): TestResponse
    {
        $name = $params['name'] ?? $params['taskId'] ?? null;

        return ($this->send)('POST', $this->url, [
            'jsonrpc' => '2.0',
            'id' => 1,
            'method' => $method,
            'params' => [...$params, '_meta' => [
                'io.modelcontextprotocol/protocolVersion' => self::VERSION,
                'io.modelcontextprotocol/clientCapabilities' => (object) $this->capabilities,
            ]],
        ], [
            'Accept' => 'application/json, text/event-stream',
            'Authorization' => "Bearer {$this->token}",
            'MCP-Protocol-Version' => self::VERSION,
            'Mcp-Method' => $method,
            ...(is_string($name) ? ['Mcp-Name' => $name] : []),
        ]);
    }

    /**
     * @param  TestResponse<Response>  $asked
     * @param  array<string, mixed>  $reply
     * @return TestResponse<Response>
     */
    private function reply(TestResponse $asked, array $reply): TestResponse
    {
        $state = $asked->json('result.requestState');
        $call = is_string($state) ? $this->asked[$state] ?? null : null;

        return $this->run([...$call ?? throw new LogicException('The server asked this client nothing here.'), 'requestState' => $state, 'inputResponses' => ['confirm' => $reply]]);
    }

    /**
     * @param  array<string, mixed>  $params
     * @return TestResponse<Response>
     */
    private function run(array $params): TestResponse
    {
        $response = $this->call('tools/call', $params);
        // A refused token has a body without JSON.
        $state = data_get(json_decode((string) $response->getContent(), associative: true), 'result.requestState');
        if (is_string($state)) {
            $this->asked[$state] = $params;
        }

        return $response;
    }
}
