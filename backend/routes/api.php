<?php

use App\Http\Controllers\Api\V1\CheckVoucherController;
use Illuminate\Support\Facades\Route;

/*
| Public API, served under /api. Versioned via the URI so v2 can live alongside v1.
*/
Route::prefix('v1')->group(function () {
    // Throttled: guessing codes must be slow, and each check may call the weather API.
    Route::post('check-voucher', CheckVoucherController::class)
        ->middleware('throttle:30,1')
        ->name('api.v1.check-voucher');
});
