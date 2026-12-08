<?php

use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

/**
 * @return TestResponse<Response>
 */
function preflight(string $origin): TestResponse
{
    return test()->call('OPTIONS', '/api/v1/check-voucher', server: [
        'HTTP_ORIGIN' => $origin,
        'HTTP_ACCESS_CONTROL_REQUEST_METHOD' => 'POST',
        'HTTP_ACCESS_CONTROL_REQUEST_HEADERS' => 'content-type',
    ]);
}

it('lets the web UI call the API from the browser', function () {
    preflight('http://localhost:9000')
        ->assertNoContent()
        ->assertHeader('Access-Control-Allow-Origin', 'http://localhost:9000')
        ->assertHeader('Access-Control-Allow-Methods', 'POST')
        ->assertHeader('Access-Control-Allow-Headers', 'content-type')
        ->assertHeader('Access-Control-Max-Age', '3600');

    test()->postJson('/api/v1/check-voucher', ['code' => 'NOPE'], ['Origin' => 'http://localhost:9000'])
        ->assertNotFound()
        ->assertHeader('Access-Control-Allow-Origin', 'http://localhost:9000');
});

it('does not let another site call the API from the browser', function () {
    $response = preflight('https://evil.example');

    expect($response->headers->get('Access-Control-Allow-Origin'))->not->toBe('https://evil.example')
        ->and($response->headers->get('Access-Control-Allow-Origin'))->not->toBe('*');
});

it('follows the configured frontend URL', function () {
    config(['cors.allowed_origins' => ['https://promo.example']]);

    preflight('https://promo.example')->assertHeader('Access-Control-Allow-Origin', 'https://promo.example');
    expect(preflight('http://localhost:9000')->headers->get('Access-Control-Allow-Origin'))->not->toBe('http://localhost:9000');
});
