-- Runs once, when the postgres volume is first initialised.
-- Dedicated database for the test suite, so RefreshDatabase never wipes the dev data.
CREATE DATABASE promocode_test OWNER promocode;
