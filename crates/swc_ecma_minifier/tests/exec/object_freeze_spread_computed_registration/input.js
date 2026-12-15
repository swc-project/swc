
const Inner = /*#__PURE__*/ Object.freeze({
  FocalTweet: "FocalTweet"
});
const Outer = /*#__PURE__*/ Object.freeze({
  ...Inner,
  Tweet: "Tweet"
});
const handlers = {
  [Outer.Tweet]: "tweetHandler",
  [Outer.FocalTweet]: "focalTweetHandler"
};

console.log(Outer.FocalTweet);
console.log(handlers.FocalTweet);
console.log(Object.prototype.hasOwnProperty.call(handlers, "undefined"));
