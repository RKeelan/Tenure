/** A failure to load something, with a cause to show to the user as its message */
export class LoadingError extends Error {}

async function request(address: string | URL) {
  try {
    return await fetch(address);
  } catch (cause) {
    throw new LoadingError("network error", { cause });
  }
}
function check(response: Response, address: string | URL) {
  if (response.ok) return response;
  throw new LoadingError(
    response.status === 404 ? "file not found" : "server error",
    { cause: `${address} (${response.status})` },
  );
}
/** Request a file that has to be there. */
export const download = async (address: string | URL) =>
  check(await request(address), address);
/**
 * Request a file, and give nothing if it isn't there. Some servers send a page
 * in place of any file that they don't have.
 */
export async function find(address: string | URL) {
  const response = await request(address);
  if (response.status === 404) return;
  const type = check(response, address).headers.get("content-type");
  return type?.includes("text/html") ? undefined : response;
}
